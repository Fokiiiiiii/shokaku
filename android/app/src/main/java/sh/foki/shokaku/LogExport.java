package sh.foki.shokaku;

import android.content.Context;
import android.content.SharedPreferences;
import android.net.Uri;

import java.io.File;
import java.io.IOException;
import java.io.OutputStream;
import java.io.RandomAccessFile;
import java.nio.charset.StandardCharsets;
import java.util.LinkedHashMap;
import java.util.Map;

final class LogExport {
    static String redact(Context context, String text) {
        SharedPreferences prefs = ServerService.settings(context);
        return LogRedaction.player(text, prefs.getString(ServerService.UID, ""),
            prefs.getString(ServerService.COMMANDER, ""));
    }

    static String redactRecords(Context context, String text) {
        StringBuilder safe = new StringBuilder();
        for (String line : text.split("(?<=\n)", -1)) safe.append(redact(context, line));
        return safe.toString();
    }

    static String tail(Context context, int maxBytes) throws IOException {
        File path = new File(context.getFilesDir(), ServerService.LOG);
        if (!path.isFile()) return "";
        try (RandomAccessFile log = new RandomAccessFile(path, "r")) {
            long length = log.length();
            byte[] data = new byte[(int) Math.min(length, maxBytes)];
            log.seek(length - data.length);
            int read = log.read(data);
            if (read < 0) return "";
            String text = new String(data, 0, read, StandardCharsets.UTF_8);
            int line = text.indexOf('\n');
            if (length > data.length && line >= 0) text = text.substring(line + 1);
            return redactRecords(context, text);
        }
    }

    static void write(Context context, Uri destination) throws IOException {
        Map<String, byte[]> entries = new LinkedHashMap<>();
        entries.put("app-events.log", redactRecords(context, AppEvents.text()).getBytes(StandardCharsets.UTF_8));
        entries.put("server.log", tail(context, 1 << 20).getBytes(StandardCharsets.UTF_8));
        OutputStream out = context.getContentResolver().openOutputStream(destination, "wt");
        if (out == null) throw new IOException("Cannot open log destination");
        LogZip.compose(out, entries);
    }
}
