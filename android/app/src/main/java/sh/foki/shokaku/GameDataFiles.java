package sh.foki.shokaku;

import java.io.IOException;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.Collection;
import java.util.HashMap;
import java.util.Map;
import java.util.stream.Stream;

final class GameDataFiles {
    /** Names the app data the tables came from. Without it they are unpacked again. */
    static final String VERSION = ".version";
    static final String COMMIT = ".commit";

    private GameDataFiles() { }

    /** The git blob hash of every table, by its path. */
    static Map<String, String> hashes(Path data) throws IOException {
        Map<String, String> files = new HashMap<>();
        try (Stream<Path> paths = Files.walk(data)) {
            for (Path file : paths.filter(Files::isRegularFile).toArray(Path[]::new)) {
                String relative = data.relativize(file).toString().replace('\\', '/');
                if (!relative.equals(VERSION) && !relative.equals(COMMIT)) files.put(relative, blobSha(file));
            }
        }
        return files;
    }

    /**
     * Moves the staged tables into place. The version marker is gone meanwhile, so a start after
     * an interruption unpacks the bundled tables instead of using a mix of old and new ones.
     */
    static void replace(Path data, Path staging, Collection<String> changed, Collection<String> removed, String commit)
        throws IOException {
        Path marker = data.resolve(VERSION);
        byte[] version = Files.readAllBytes(marker);
        for (String relative : changed) {
            if (!Files.isRegularFile(inside(staging, relative))) throw new IOException("Not staged: " + relative);
            inside(data, relative);
        }
        for (String relative : removed) inside(data, relative);
        Files.delete(marker);
        for (String relative : removed) Files.deleteIfExists(inside(data, relative));
        for (String relative : changed) {
            Path target = inside(data, relative);
            Files.createDirectories(target.getParent());
            Files.move(inside(staging, relative), target, StandardCopyOption.REPLACE_EXISTING);
        }
        Files.write(data.resolve(COMMIT), commit.getBytes(StandardCharsets.US_ASCII));
        Path written = staging.resolve(VERSION);
        Files.write(written, version);
        Files.move(written, marker, StandardCopyOption.ATOMIC_MOVE);
    }

    static Path inside(Path directory, String relative) throws IOException {
        Path target = directory.resolve(relative).normalize();
        if (!target.startsWith(directory) || target.equals(directory)
            || target.equals(directory.resolve(VERSION)) || target.equals(directory.resolve(COMMIT))) {
            throw new IOException("Invalid path");
        }
        return target;
    }

    static String blobSha(byte[] body) throws IOException {
        MessageDigest digest = sha1(body.length);
        digest.update(body);
        return hex(digest);
    }

    private static String blobSha(Path file) throws IOException {
        MessageDigest digest = sha1(Files.size(file));
        try (InputStream in = Files.newInputStream(file)) {
            byte[] buffer = new byte[65536];
            for (int n; (n = in.read(buffer)) > 0; ) digest.update(buffer, 0, n);
        }
        return hex(digest);
    }

    private static MessageDigest sha1(long length) throws IOException {
        try {
            MessageDigest digest = MessageDigest.getInstance("SHA-1");
            digest.update(("blob " + length + "\0").getBytes(StandardCharsets.US_ASCII));
            return digest;
        } catch (NoSuchAlgorithmException ex) {
            throw new IOException(ex);
        }
    }

    private static String hex(MessageDigest digest) {
        StringBuilder hex = new StringBuilder();
        for (byte b : digest.digest()) hex.append(String.format("%02x", b));
        return hex.toString();
    }
}
