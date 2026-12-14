package sh.foki.shokaku;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Intent;
import android.content.pm.ServiceInfo;
import android.os.Build;

final class ServiceNotice {
    static void start(Service service, int id, String channel, int label) {
        NotificationManager manager = service.getSystemService(NotificationManager.class);
        manager.createNotificationChannel(new NotificationChannel(
            channel, service.getString(label), NotificationManager.IMPORTANCE_LOW));
        PendingIntent open = PendingIntent.getActivity(service, 0,
            new Intent(service, MainActivity.class).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
            PendingIntent.FLAG_IMMUTABLE);
        Notification notification = new Notification.Builder(service, channel)
            .setSmallIcon(R.drawable.ic_service)
            .setContentTitle(service.getString(R.string.app_name))
            .setContentText(service.getString(label))
            .setContentIntent(open)
            .setOngoing(true)
            .build();
        if (Build.VERSION.SDK_INT >= 34) {
            service.startForeground(id, notification, ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE);
        } else {
            service.startForeground(id, notification);
        }
    }
}
