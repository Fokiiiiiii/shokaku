package sh.foki.shokaku;

import java.util.Arrays;
import java.util.Collections;
import java.util.List;

final class UpdateCheckerChecks {
    private static final String REPO = "owner/repo";

    public static void main(String[] args) {
        repositories();
        versions();
        newest();
        hashes();
        urls();
    }

    private static void repositories() {
        check(UpdateChecker.validRepository("owner/repo"), "repository");
        for (String bad : new String[]{null, "", "owner", "../repo", "owner/..", "a/b/c", "own er/repo", "owner/repo?x"}) {
            check(!UpdateChecker.validRepository(bad), "repository " + bad);
        }
    }

    private static void versions() {
        check("1.2".equals(UpdateChecker.versionOfTag("android-v1.2")), "tag version");
        for (String bad : new String[]{null, "v1.2", "android-v", "android-v1.2.3.4.5", "android-v1.x", "android-v1234567"}) {
            check(UpdateChecker.versionOfTag(bad) == null, "tag " + bad);
        }
        check(UpdateChecker.compare("1.10", "1.9") > 0, "numeric compare");
        check(UpdateChecker.compare("1.0", "1") == 0, "padded compare");
        check(UpdateChecker.compare("2", "10") < 0, "major compare");
    }

    private static UpdateChecker.ReleaseInfo release(String tag, boolean draft, boolean prerelease, boolean sums, String apkRepo) {
        UpdateChecker.Asset apk = new UpdateChecker.Asset(UpdateChecker.APK, UpdateChecker.assetUrl(apkRepo, tag, UpdateChecker.APK));
        UpdateChecker.Asset sum = new UpdateChecker.Asset(UpdateChecker.SUMS, UpdateChecker.assetUrl(REPO, tag, UpdateChecker.SUMS));
        List<UpdateChecker.Asset> assets = sums ? Arrays.asList(apk, sum) : Collections.singletonList(apk);
        return new UpdateChecker.ReleaseInfo(tag, draft, prerelease, assets);
    }

    private static void newest() {
        List<UpdateChecker.ReleaseInfo> releases = Arrays.asList(
            release("android-v1.1", false, false, true, REPO),
            release("android-v1.3", false, false, true, REPO),
            release("android-v1.9", true, false, true, REPO),
            release("android-v1.8", false, true, true, REPO),
            release("android-v1.7", false, false, false, REPO),
            release("android-v1.6", false, false, true, "other/repo"));
        check("android-v1.3".equals(UpdateChecker.newest(REPO, "1.0", releases)), "newest stable release with checksum");
        check(UpdateChecker.newest(REPO, "1.3", releases) == null, "no release newer than current");
        check(UpdateChecker.newest("bad", "1.0", releases) == null, "invalid repository");
        check(UpdateChecker.newest(REPO, "x", releases) == null, "invalid current version");
    }

    private static void hashes() {
        String hash = "0123456789abcdef0123456789abcdef0123456789ABCDEF0123456789abcdef";
        String sums = hash + "  shokaku.apk\r\n" + "f".repeat(64) + "  other.apk\n";
        check(hash.toLowerCase(java.util.Locale.ROOT).equals(UpdateChecker.expectedHash(sums, "shokaku.apk")), "hash lookup");
        check(UpdateChecker.expectedHash(sums, "missing.apk") == null, "missing hash");
        check(UpdateChecker.expectedHash("short  shokaku.apk", "shokaku.apk") == null, "malformed hash");
    }

    private static void urls() {
        check(UpdateChecker.isTrustedUrl("https://github.com/o/r/releases/download/t/a"), "github url");
        check(UpdateChecker.isTrustedUrl("https://objects.githubusercontent.com/x"), "asset host");
        for (String bad : new String[]{"http://github.com/x", "https://evil.example/x", "https://github.com.evil.example/x",
            "https://user@github.com/x", "https://github.com:8443/x", "ftp://github.com/x", "not a url"}) {
            check(!UpdateChecker.isTrustedUrl(bad), "url " + bad);
        }
    }

    private static void check(boolean condition, String name) {
        if (!condition) throw new AssertionError(name);
    }
}
