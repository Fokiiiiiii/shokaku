package sh.foki.shokaku;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.net.HttpURLConnection;
import java.net.URI;
import java.net.URISyntaxException;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.function.BooleanSupplier;
import java.util.stream.Stream;

final class GameDataUpdater {
    static final String COMMIT = ".commit";
    private static final String REPOSITORY = "Fokiiiiiii/amagi-data";
    private static final String REGION = "JP/";
    private static final int MAX_FILE = 64 << 20;

    private GameDataUpdater() { }

    static void run(Path data, Path staging, BooleanSupplier cancelled) {
        try {
            String message = update(data, staging, cancelled);
            if (message != null) record("GameData: " + message);
        } catch (IOException | org.json.JSONException | URISyntaxException ex) {
            record("GameData update skipped: " + ex);
        } finally {
            try {
                deleteTree(staging);
            } catch (IOException ignored) {
            }
        }
    }

    private static void record(String message) {
        AppEvents.record(message);
        android.util.Log.w("Shokaku", message);
    }

    private static String update(Path data, Path staging, BooleanSupplier cancelled)
        throws IOException, org.json.JSONException, URISyntaxException {
        Path marker = data.resolve(COMMIT);
        if (!Files.isRegularFile(marker)) return null;
        String current = new String(Files.readAllBytes(marker), StandardCharsets.US_ASCII).trim();
        String latest = new String(get("https://api.github.com/repos/" + REPOSITORY + "/commits/main",
            "application/vnd.github.sha", 256), StandardCharsets.US_ASCII).trim();
        if (latest.length() != 40 || latest.equals(current)) return null;

        Map<String, String> before = tree(current);
        Map<String, String> after = tree(latest);
        List<String> removed = new ArrayList<>();
        List<String> changed = new ArrayList<>();
        for (Map.Entry<String, String> entry : after.entrySet()) {
            if (!entry.getValue().equals(before.get(entry.getKey()))) changed.add(entry.getKey());
        }
        for (String path : before.keySet()) {
            if (!after.containsKey(path)) removed.add(path);
        }

        deleteTree(staging);
        Files.createDirectories(staging);
        for (String relative : changed) {
            if (cancelled.getAsBoolean()) throw new IOException("Stopped");
            Path target = staging.resolve(relative).normalize();
            if (!target.startsWith(staging)) throw new IOException("Invalid path");
            Files.createDirectories(target.getParent());
            byte[] body = get(new URI("https", "raw.githubusercontent.com", "/" + REPOSITORY + "/" + latest + "/" + REGION + relative, null)
                .toASCIIString(), "application/octet-stream", MAX_FILE);
            if (!blobSha(body).equals(after.get(relative))) throw new IOException("Hash mismatch: " + relative);
            Files.write(target, body);
        }
        for (String relative : removed) {
            Path target = data.resolve(relative).normalize();
            if (target.startsWith(data) && !target.equals(marker)) Files.deleteIfExists(target);
        }
        for (String relative : changed) {
            Path target = data.resolve(relative).normalize();
            Files.createDirectories(target.getParent());
            Files.move(staging.resolve(relative), target, StandardCopyOption.REPLACE_EXISTING);
        }
        Files.write(marker, latest.getBytes(StandardCharsets.US_ASCII));
        return current.substring(0, 7) + " -> " + latest.substring(0, 7) + " (" + changed.size() + " files)";
    }

    private static Map<String, String> tree(String commit) throws IOException, org.json.JSONException {
        String base = "https://api.github.com/repos/" + REPOSITORY + "/git/trees/";
        JSONArray root = new JSONObject(new String(get(base + commit, "application/vnd.github+json", 4 << 20),
            StandardCharsets.UTF_8)).getJSONArray("tree");
        String region = null;
        for (int i = 0; i < root.length(); i++) {
            JSONObject entry = root.getJSONObject(i);
            if (REGION.equals(entry.getString("path") + "/") && "tree".equals(entry.getString("type"))) {
                region = entry.getString("sha");
            }
        }
        if (region == null) throw new IOException("Region missing");
        JSONObject listing = new JSONObject(new String(get(base + region + "?recursive=1", "application/vnd.github+json",
            32 << 20), StandardCharsets.UTF_8));
        if (listing.optBoolean("truncated")) throw new IOException("Tree is truncated");
        JSONArray nodes = listing.getJSONArray("tree");
        Map<String, String> files = new HashMap<>();
        for (int i = 0; i < nodes.length(); i++) {
            JSONObject node = nodes.getJSONObject(i);
            if ("blob".equals(node.getString("type"))) files.put(node.getString("path"), node.getString("sha"));
        }
        return files;
    }

    private static HttpURLConnection open(String url, String accept) throws IOException {
        for (int hop = 0; hop < 5; hop++) {
            URL parsed = new URL(url);
            String host = parsed.getHost();
            if (!"https".equals(parsed.getProtocol()) || !(host.equals("api.github.com")
                || host.equals("raw.githubusercontent.com") || host.endsWith(".githubusercontent.com"))) {
                throw new IOException("Untrusted URL");
            }
            HttpURLConnection connection = (HttpURLConnection) parsed.openConnection();
            connection.setInstanceFollowRedirects(false);
            connection.setConnectTimeout(8_000);
            connection.setReadTimeout(30_000);
            connection.setRequestProperty("Accept", accept);
            connection.setRequestProperty("User-Agent", "Shokaku");
            int code = connection.getResponseCode();
            if (code == HttpURLConnection.HTTP_OK) return connection;
            String location = connection.getHeaderField("Location");
            connection.disconnect();
            if (code >= 301 && code <= 308 && code != 304 && location != null) {
                url = new URL(parsed, location).toString();
                continue;
            }
            throw new IOException("HTTP " + code);
        }
        throw new IOException("Too many redirects");
    }

    private static byte[] get(String url, String accept, int limit) throws IOException {
        HttpURLConnection connection = open(url, accept);
        try (InputStream in = connection.getInputStream()) {
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] buffer = new byte[16384];
            for (int n; (n = in.read(buffer)) > 0; ) {
                if (out.size() + n > limit) throw new IOException("Response is too large");
                out.write(buffer, 0, n);
            }
            return out.toByteArray();
        } finally {
            connection.disconnect();
        }
    }

    private static String blobSha(byte[] body) throws IOException {
        try {
            MessageDigest digest = MessageDigest.getInstance("SHA-1");
            digest.update(("blob " + body.length + "\0").getBytes(StandardCharsets.US_ASCII));
            digest.update(body);
            StringBuilder hex = new StringBuilder();
            for (byte b : digest.digest()) hex.append(String.format("%02x", b));
            return hex.toString();
        } catch (NoSuchAlgorithmException ex) {
            throw new IOException(ex);
        }
    }

    private static void deleteTree(Path path) throws IOException {
        if (!Files.exists(path)) return;
        try (Stream<Path> paths = Files.walk(path)) {
            for (Path item : paths.sorted(Comparator.reverseOrder()).toArray(Path[]::new)) Files.delete(item);
        }
    }
}
