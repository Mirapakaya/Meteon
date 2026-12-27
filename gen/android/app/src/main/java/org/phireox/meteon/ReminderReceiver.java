package org.phireox.meteon;

import android.app.Notification;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.os.Build;
import com.tessera.TesseraGameActivity;

/**
 * Receives scheduled local reminder alarms and boot/package-update broadcasts
 * to re-register persisted AlarmManager reminders after device reboot.
 */
public final class ReminderReceiver extends BroadcastReceiver {
    @Override
    public void onReceive(Context context, Intent intent) {
        if (context == null || intent == null) {
            return;
        }
        String action = intent.getAction();
        if (Intent.ACTION_BOOT_COMPLETED.equals(action)
                || Intent.ACTION_MY_PACKAGE_REPLACED.equals(action)) {
            ReminderBridge.restoreAll(context);
            return;
        }
        if (!ReminderBridge.ACTION_FIRE.equals(action)) {
            return;
        }
        String id = intent.getStringExtra(ReminderBridge.EXTRA_ID);
        String title = intent.getStringExtra(ReminderBridge.EXTRA_TITLE);
        String body = intent.getStringExtra(ReminderBridge.EXTRA_BODY);
        ReminderBridge.removePersisted(context, id);
        ReminderBridge.ensureChannel(context);

        if (!ReminderBridge.hasNotificationPermission(context)) {
            return;
        }
        NotificationManager nm =
                (NotificationManager) context.getSystemService(Context.NOTIFICATION_SERVICE);
        if (nm == null) {
            return;
        }
        Intent launch = new Intent(context, TesseraGameActivity.class);
        launch.setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);
        PendingIntent contentPi = PendingIntent.getActivity(
                context,
                id == null ? 0 : (id.hashCode() & 0x7fffffff),
                launch,
                PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);

        Notification.Builder builder = Build.VERSION.SDK_INT >= 26
                ? new Notification.Builder(context, ReminderBridge.CHANNEL_ID)
                : new Notification.Builder(context);
        builder.setSmallIcon(R.mipmap.ic_launcher)
                .setContentTitle(title == null || title.isEmpty() ? "Meteon reminder" : title)
                .setContentText(body == null ? "" : body)
                .setAutoCancel(true)
                .setContentIntent(contentPi);

        int notifId = id == null ? 1 : (id.hashCode() & 0x7fffffff);
        nm.notify(notifId, builder.build());
    }
}
