package sh.foki.shokaku;

final class ErrorHints {
    static int messageFor(String code, String detail) {
        String lower = detail == null ? "" : detail.toLowerCase(java.util.Locale.ROOT);
        if (lower.contains("no space left") || lower.contains("disk quota")) return R.string.err_no_space;
        if (lower.contains("checksum")) return R.string.err_update_corrupt;
        return switch (code) {
            case "SERVER_START_TIMEOUT" -> R.string.err_server_timeout;
            case "VPN" -> R.string.err_vpn;
            case "LAUNCH" -> R.string.err_launch;
            case "LOG" -> R.string.err_log;
            default -> R.string.err_update;
        };
    }
}
