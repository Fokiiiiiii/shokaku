package sh.foki.shokaku;

import java.time.Instant;
import java.util.ArrayDeque;

final class AppEvents {
    private static final ArrayDeque<String> EVENTS = new ArrayDeque<>();

    static synchronized void record(String message) {
        if (EVENTS.size() >= 160) EVENTS.removeFirst();
        EVENTS.addLast(Instant.now() + " " + message);
    }

    static synchronized String text() {
        StringBuilder result = new StringBuilder();
        for (String event : EVENTS) result.append(event).append('\n');
        return result.toString();
    }
}
