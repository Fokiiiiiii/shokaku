package sh.foki.shokaku;

import java.net.URI;
import java.net.URISyntaxException;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Locale;
import java.util.Set;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

final class UpdateChecker {
    static final String TAG_PREFIX = "android-v";
    static final String APK = "shokaku.apk";
    static final String SUMS = "SHA256SUMS";

    private static final Pattern REPOSITORY = Pattern.compile("[A-Za-z0-9._-]+/[A-Za-z0-9._-]+");
    private static final Pattern VERSION = Pattern.compile("\\d{1,6}(?:\\.\\d{1,6}){0,3}");
    private static final Pattern SUM_LINE = Pattern.compile("([0-9a-fA-F]{64}) {2}(\\S.*)");
    private static final Set<String> HOSTS = new HashSet<>(Arrays.asList(
        "api.github.com", "github.com", "objects.githubusercontent.com", "release-assets.githubusercontent.com"));

    private UpdateChecker() { }

    static final class Asset {
        final String name;
        final String url;

        Asset(String name, String url) {
            this.name = name;
            this.url = url;
        }
    }

    static final class ReleaseInfo {
        final String tag;
        final boolean draft;
        final boolean prerelease;
        final List<Asset> assets;

        ReleaseInfo(String tag, boolean draft, boolean prerelease, List<Asset> assets) {
            this.tag = tag;
            this.draft = draft;
            this.prerelease = prerelease;
            this.assets = assets;
        }
    }

    static boolean validRepository(String repository) {
        if (repository == null || !REPOSITORY.matcher(repository).matches()) return false;
        for (String part : repository.split("/")) {
            if (part.equals(".") || part.equals("..")) return false;
        }
        return true;
    }

    static String versionOfTag(String tag) {
        if (tag == null || !tag.startsWith(TAG_PREFIX)) return null;
        String version = tag.substring(TAG_PREFIX.length());
        return VERSION.matcher(version).matches() ? version : null;
    }

    static int compare(String left, String right) {
        String[] a = left.split("\\.");
        String[] b = right.split("\\.");
        for (int index = 0; index < Math.max(a.length, b.length); index++) {
            int x = index < a.length ? Integer.parseInt(a[index]) : 0;
            int y = index < b.length ? Integer.parseInt(b[index]) : 0;
            if (x != y) return Integer.compare(x, y);
        }
        return 0;
    }

    static String assetUrl(String repository, String tag, String name) {
        return "https://github.com/" + repository + "/releases/download/" + tag + "/" + name;
    }

    static String newest(String repository, String current, List<ReleaseInfo> releases) {
        if (!validRepository(repository) || !VERSION.matcher(current).matches()) return null;
        String bestVersion = current;
        String bestTag = null;
        for (ReleaseInfo release : releases) {
            if (release.draft || release.prerelease) continue;
            String version = versionOfTag(release.tag);
            if (version == null || compare(version, bestVersion) <= 0) continue;
            if (!hasAsset(release, APK, assetUrl(repository, release.tag, APK))) continue;
            if (!hasAsset(release, SUMS, assetUrl(repository, release.tag, SUMS))) continue;
            bestVersion = version;
            bestTag = release.tag;
        }
        return bestTag;
    }

    private static boolean hasAsset(ReleaseInfo release, String name, String expectedUrl) {
        for (Asset asset : release.assets) {
            if (asset.name.equals(name) && asset.url.equals(expectedUrl)) return true;
        }
        return false;
    }

    static String expectedHash(String sums, String name) {
        for (String line : sums.split("\\r?\\n")) {
            Matcher match = SUM_LINE.matcher(line);
            if (match.matches() && match.group(2).equals(name)) return match.group(1).toLowerCase(Locale.ROOT);
        }
        return null;
    }

    static boolean isTrustedUrl(String url) {
        try {
            URI uri = new URI(url);
            String host = uri.getHost();
            return "https".equals(uri.getScheme()) && uri.getUserInfo() == null
                && (uri.getPort() == -1 || uri.getPort() == 443)
                && host != null && HOSTS.contains(host.toLowerCase(Locale.ROOT));
        } catch (URISyntaxException exception) {
            return false;
        }
    }
}
