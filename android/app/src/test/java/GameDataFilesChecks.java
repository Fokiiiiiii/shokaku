package sh.foki.shokaku;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Comparator;
import java.util.List;
import java.util.Map;
import java.util.stream.Stream;

final class GameDataFilesChecks {
    public static void main(String[] args) throws IOException {
        Path root = Files.createTempDirectory("shokaku-gamedata-checks");
        try {
            replacesTheTables(root.resolve("complete"));
            keepsTheTablesWhenSomethingIsNotStaged(root.resolve("unstaged"));
            leavesNoMarkerWhenInterrupted(root.resolve("interrupted"));
        } finally {
            try (Stream<Path> paths = Files.walk(root)) {
                for (Path item : paths.sorted(Comparator.reverseOrder()).toArray(Path[]::new)) Files.delete(item);
            }
        }
    }

    private static void replacesTheTables(Path root) throws IOException {
        Path data = tables(root);
        write(root.resolve("staging/ShareCfg/a.json"), "new");
        write(root.resolve("staging/ShareCfg/c.json"), "added");
        GameDataFiles.replace(data, root.resolve("staging"), List.of("ShareCfg/a.json", "ShareCfg/c.json"),
            List.of("ShareCfg/b.json"), "2222222");
        check(GameDataFiles.hashes(data).equals(Map.of(
            "ShareCfg/a.json", GameDataFiles.blobSha("new".getBytes()),
            "ShareCfg/c.json", GameDataFiles.blobSha("added".getBytes()))), "tables are replaced");
        check(read(data.resolve(".commit")).equals("2222222"), "commit is recorded");
        check(read(data.resolve(".version")).equals("app"), "version marker is back");
        check(GameDataFiles.blobSha("hello\n".getBytes()).equals("ce013625030ba8dba906f756967f9e9ca394464a"),
            "hashes are the ones git uses");
    }

    private static void keepsTheTablesWhenSomethingIsNotStaged(Path root) throws IOException {
        Path data = tables(root);
        write(root.resolve("staging/ShareCfg/a.json"), "new");
        fails(() -> GameDataFiles.replace(data, root.resolve("staging"),
            List.of("ShareCfg/a.json", "ShareCfg/c.json"), List.of("ShareCfg/b.json"), "2222222"));
        fails(() -> GameDataFiles.replace(data, root.resolve("staging"), List.of(), List.of("../other"), "2222222"));
        fails(() -> GameDataFiles.replace(data, root.resolve("staging"), List.of(), List.of(".version"), "2222222"));
        check(read(data.resolve("ShareCfg/a.json")).equals("old"), "nothing was replaced");
        check(read(data.resolve("ShareCfg/b.json")).equals("gone"), "nothing was removed");
        check(read(data.resolve(".version")).equals("app"), "version marker stays");
        check(read(data.resolve(".commit")).equals("1111111"), "commit stays");
    }

    private static void leavesNoMarkerWhenInterrupted(Path root) throws IOException {
        Path data = tables(root);
        write(root.resolve("staging/ShareCfg/a.json"), "new");
        write(root.resolve("staging/blocked/c.json"), "added");
        write(data.resolve("blocked"), "a file where a directory is needed");
        fails(() -> GameDataFiles.replace(data, root.resolve("staging"),
            List.of("ShareCfg/a.json", "blocked/c.json"), List.of(), "2222222"));
        check(!Files.exists(data.resolve(".version")), "a mix of tables is not taken for complete");
    }

    private static Path tables(Path root) throws IOException {
        Path data = root.resolve("gamedata");
        write(data.resolve("ShareCfg/a.json"), "old");
        write(data.resolve("ShareCfg/b.json"), "gone");
        write(data.resolve(".version"), "app");
        write(data.resolve(".commit"), "1111111");
        return data;
    }

    private static void write(Path path, String text) throws IOException {
        Files.createDirectories(path.getParent());
        Files.write(path, text.getBytes());
    }

    private static String read(Path path) throws IOException { return new String(Files.readAllBytes(path)); }

    private interface Step { void run() throws IOException; }

    private static void fails(Step step) {
        try {
            step.run();
        } catch (IOException expected) {
            return;
        }
        throw new AssertionError("expected a failure");
    }

    private static void check(boolean ok, String what) {
        if (!ok) throw new AssertionError(what);
    }
}
