package sh.foki.shokaku;

import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.os.IBinder;

import java.io.File;
import java.io.IOException;
import java.io.InputStream;
import java.io.RandomAccessFile;
import java.net.InetSocketAddress;
import java.net.Socket;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.Comparator;
import java.util.Map;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.stream.Stream;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;

public final class ServerService extends Service {
    static final int PORT = 18080;
    static final String ADDRESS = "127.0.0.1:18080";
    static final String UPSTREAM = "blhxjploginapi.azurlane.jp:80";
    static final String UID = "sdk_uid";
    static final String COMMANDER = "commander_id";
    static final String LOG = "server.log";
    private static final int LOG_LIMIT = 1 << 20;
    private static final ExecutorService WORKER = Executors.newSingleThreadExecutor();
    static volatile int state = ProgressSteps.OFF;
    private volatile boolean cancelled;
    private boolean started;
    private Process process;

    @Override public IBinder onBind(Intent intent) { return null; }

    @Override public int onStartCommand(Intent intent, int flags, int startId) {
        if (!started) {
            started = true;
            state = ProgressSteps.BOOT;
            ServiceNotice.start(this, 1, "server", R.string.server_service);
            WORKER.execute(this::supervise);
        }
        return START_NOT_STICKY;
    }

    private void supervise() {
        File log = new File(getFilesDir(), LOG);
        boolean updateChecked = false;
        while (!cancelled) {
            state = ProgressSteps.BOOT;
            Process child = null;
            Thread reader = null;
            try {
                Path files = getFilesDir().toPath();
                Path data = prepareData(files);
                if (cancelled) break;
                if (!updateChecked && settings(this).getBoolean("data_update", true)) {
                    updateChecked = true;
                    GameDataUpdater.run(data, files.resolve("gamedata-update"), () -> cancelled);
                    if (cancelled) break;
                    data = prepareData(files);
                }
                ProcessBuilder command = command(files, data);
                synchronized (this) {
                    if (cancelled) break;
                    process = child = command.start();
                }
                Process running = child;
                reader = new Thread(() -> capture(running, log), "shokaku-server-output");
                reader.start();
                while (!cancelled && child.isAlive() && !ready()) Thread.sleep(100);
                if (!cancelled && child.isAlive()) state = ProgressSteps.UP;
                int status = child.waitFor();
                if (!cancelled) AppEvents.record("Server exited: " + status);
            } catch (IOException | RuntimeException ex) {
                if (!cancelled) AppEvents.record("Server: " + ex);
            } catch (InterruptedException ex) {
                Thread.currentThread().interrupt();
                break;
            } finally {
                synchronized (this) {
                    if (child != null && child.isAlive()) child.destroyForcibly();
                    process = null;
                }
                if (reader != null) {
                    try {
                        reader.join();
                    } catch (InterruptedException ex) {
                        Thread.currentThread().interrupt();
                    }
                }
            }
            if (cancelled) break;
            state = ProgressSteps.BAD;
            try {
                Thread.sleep(3000);
            } catch (InterruptedException ex) {
                Thread.currentThread().interrupt();
                break;
            }
        }
    }

    private ProcessBuilder command(Path files, Path data) throws IOException {
        Path stateDir = files.resolve("state");
        Files.createDirectories(stateDir);
        Path database = stateDir.resolve("state.redb");
        File external = getExternalFilesDir(null);
        if (external != null && !Files.exists(database)) {
            Path importDir = external.toPath().resolve("import");
            copyIfNew(importDir, stateDir, "state.json");
            copyIfNew(importDir, stateDir, "snapshot.frames");
        }
        String exe = new File(getApplicationInfo().nativeLibraryDir, "libshokaku_server.so").getPath();
        ProcessBuilder command = new ProcessBuilder(exe, ADDRESS, "JP")
            .directory(files.toFile()).redirectErrorStream(true);
        Map<String, String> env = command.environment();
        env.put("SHOKAKU_GAMEDATA", data.toString());
        env.put("SHOKAKU_PLAYER_STATE", database.toString());
        env.put("SHOKAKU_ADVERTISE", ADDRESS);
        env.put("SHOKAKU_GATEWAY_RELAY", UPSTREAM);
        env.put("SHOKAKU_GATEWAY_RELAY_ADVERTISE", ADDRESS);
        env.put("SHOKAKU_SDK_TRUST", "1");
        env.put("SHOKAKU_ADMIN_API", "off");
        env.put("SHOKAKU_DATA_UPDATE", "0");
        env.put("SHOKAKU_PACKET_TRACE", "1");
        SharedPreferences prefs = settings(this);
        String uid = prefs.getString(UID, "");
        String commander = prefs.getString(COMMANDER, "");
        env.put("SHOKAKU_SDK_UID", uid);
        if (!uid.isEmpty() && !commander.isEmpty()) {
            env.put("SHOKAKU_SDK_ACCOUNT", "yostarjp:" + uid + ":" + commander);
        }
        Path snapshot = stateDir.resolve("snapshot.frames");
        if (Files.isRegularFile(snapshot)) env.put("SHOKAKU_LOGIN_SNAPSHOT", snapshot.toString());
        return command;
    }

    static SharedPreferences settings(Context context) {
        return context.getSharedPreferences("shokaku", MODE_PRIVATE);
    }

    private static boolean ready() {
        try (Socket socket = new Socket()) {
            socket.connect(new InetSocketAddress("127.0.0.1", PORT), 100);
            return true;
        } catch (IOException ex) {
            return false;
        }
    }

    private Path prepareData(Path files) throws IOException {
        String version;
        try (InputStream in = getAssets().open("gamedata.version")) {
            byte[] bytes = new byte[64];
            int n = 0;
            for (int read; n < bytes.length && (read = in.read(bytes, n, bytes.length - n)) > 0; ) {
                n += read;
            }
            if (n <= 0 || n == bytes.length) throw new IOException("Invalid GameData version");
            version = new String(bytes, 0, n, StandardCharsets.US_ASCII).trim();
        }
        Path data = files.resolve("gamedata");
        Path marker = data.resolve(GameDataFiles.VERSION);
        if (Files.isRegularFile(marker)
            && version.equals(new String(Files.readAllBytes(marker), StandardCharsets.US_ASCII))) {
            Path commit = data.resolve(GameDataFiles.COMMIT);
            if (!Files.exists(commit)) {
                try (InputStream in = getAssets().open("gamedata.commit")) {
                    Files.copy(in, commit);
                } catch (IOException ignored) {
                }
            }
            return data;
        }
        Path staging = files.resolve("gamedata-staging");
        deleteTree(staging);
        Files.createDirectories(staging);
        try (ZipInputStream zip = new ZipInputStream(getAssets().open("gamedata.zip"))) {
            byte[] buffer = new byte[65536];
            for (ZipEntry entry; (entry = zip.getNextEntry()) != null; ) {
                Path target = staging.resolve(entry.getName()).normalize();
                if (!target.startsWith(staging)) throw new IOException("Invalid GameData archive");
                if (entry.isDirectory()) {
                    Files.createDirectories(target);
                } else {
                    Files.createDirectories(target.getParent());
                    try (var out = Files.newOutputStream(target)) {
                        for (int n; (n = zip.read(buffer)) != -1; ) {
                            if (cancelled) throw new IOException("GameData extraction stopped");
                            out.write(buffer, 0, n);
                        }
                    }
                }
            }
        }
        Files.write(staging.resolve(GameDataFiles.VERSION), version.getBytes(StandardCharsets.US_ASCII));
        try (InputStream in = getAssets().open("gamedata.commit")) {
            Files.copy(in, staging.resolve(GameDataFiles.COMMIT));
        } catch (IOException ignored) {
        }
        deleteTree(data);
        return Files.move(staging, data, StandardCopyOption.ATOMIC_MOVE);
    }

    private static void copyIfNew(Path from, Path to, String name) throws IOException {
        Path target = to.resolve(name);
        Path source = from.resolve(name);
        if (Files.isRegularFile(source) && !Files.exists(target)) {
            Path staging = to.resolve(name + ".importing");
            Files.copy(source, staging, StandardCopyOption.REPLACE_EXISTING);
            Files.move(staging, target, StandardCopyOption.ATOMIC_MOVE);
        }
    }

    private static void deleteTree(Path path) throws IOException {
        if (!Files.exists(path)) return;
        try (Stream<Path> paths = Files.walk(path)) {
            for (Path item : paths.sorted(Comparator.reverseOrder()).toArray(Path[]::new)) Files.delete(item);
        }
    }

    private static void capture(Process child, File log) {
        try (InputStream in = child.getInputStream(); RandomAccessFile out = new RandomAccessFile(log, "rw")) {
            byte[] buffer = new byte[8192];
            for (int n; (n = in.read(buffer)) != -1; ) {
                long len = out.length();
                if (len + n > LOG_LIMIT) {
                    byte[] tail = new byte[(int) Math.min(len, LOG_LIMIT / 2)];
                    out.seek(len - tail.length);
                    out.readFully(tail);
                    out.seek(0);
                    out.write(tail);
                    out.setLength(tail.length);
                } else {
                    out.seek(len);
                }
                out.write(buffer, 0, n);
            }
        } catch (IOException ex) {
            if (child.isAlive()) AppEvents.record("Server log: " + ex);
        }
    }

    @Override public synchronized void onDestroy() {
        cancelled = true;
        if (process != null) process.destroyForcibly();
        state = ProgressSteps.OFF;
        stopForeground(STOP_FOREGROUND_REMOVE);
        super.onDestroy();
    }
}
