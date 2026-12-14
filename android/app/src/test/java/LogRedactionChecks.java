package sh.foki.shokaku;

final class LogRedactionChecks {
    public static void main(String[] args) {
        String sensitive = "SDK login uid=12345 channel=yostarjp\n";
        String once = LogRedaction.player(sensitive, "12345", "777");
        check("SDK login uid=[redacted] channel=yostarjp\n".equals(once), "trailing newline adds no extra marker: " + once);

        String log = "listening\n" + sensitive + "packet out 10021 0\npacket in 11001 5\n";
        StringBuilder perLine = new StringBuilder();
        for (String line : log.split("(?<=\n)", -1)) perLine.append(LogRedaction.player(line, "12345", "777"));
        check(perLine.toString().equals("listening\nSDK login uid=[redacted] channel=yostarjp\npacket out 10021 0\npacket in 11001 5\n"),
            "per-line redaction keeps later records: " + perLine);

        check(!LogRedaction.player("account 12345 logged in", "12345").contains("12345"), "configured id is removed");
        check(!LogRedaction.player("yostarjp:12345:777", "").contains("12345"), "sdk account is removed");
        check(!LogRedaction.text("Authorization: Bearer abc.def").contains("abc.def"), "authorization header is removed");
        check(LogRedaction.text("packet in 10020 0\n").equals("packet in 10020 0\n"), "plain records are untouched");
    }

    private static void check(boolean condition, String name) {
        if (!condition) throw new AssertionError(name);
    }
}
