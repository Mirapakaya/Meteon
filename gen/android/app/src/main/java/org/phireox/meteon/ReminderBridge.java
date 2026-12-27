package org.phireox.meteon;

import android.app.Activity;
import android.app.AlarmManager;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.os.Build;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import org.json.JSONObject;

/**
 * Minimal Android host bridge for local AlarmManager reminders, notification
 * channels, runtime notification permission, and reboot rescheduling.
 * Contains zero application business logic.
 */
public final class ReminderBridge {
    public static final String CHANNEL_ID = "meteon_reminders";
    public static final String ACTION_FIRE = "org.phireox.meteon.ACTION_FIRE_REMINDER";
    public static final String EXTRA_ID = "reminder_id";
    public static final String EXTRA_TITLE = "reminder_title";
    public static final String EXTRA_BODY = "reminder_body";
    private static final String PREFS = "meteon_reminders";
    private static final int REQ_POST_NOTIF = 4051;

    private ReminderBridge() {}

    public static void ensureChannel(Context ctx) {
        if (Build.VERSION.SDK_INT >= 26) {
            NotificationManager nm =
                    (NotificationManager) ctx.getSystemService(Context.NOTIFICATION_SERVICE);
            if (nm == null || nm.getNotificationChannel(CHANNEL_ID) != null) {
                return;
            }
            NotificationChannel ch = new NotificationChannel(
                    CHANNEL_ID, "Reminders", NotificationManager.IMPORTANCE_HIGH);
            ch.setDescription("Local task and note reminders");
            nm.createNotificationChannel(ch);
        }
    }

    public static boolean hasNotificationPermission(Context ctx) {
        NotificationManager nm =
                (NotificationManager) ctx.getSystemService(Context.NOTIFICATION_SERVICE);
        if (nm != null && !nm.areNotificationsEnabled()) {
            return false;
        }
        if (Build.VERSION.SDK_INT >= 33) {
            return ctx.checkSelfPermission("android.permission.POST_NOTIFICATIONS")
                    == PackageManager.PERMISSION_GRANTED;
        }
        return true;
    }

    public static boolean requestNotificationPermission(Context ctx) {
        if (Build.VERSION.SDK_INT < 33) {
            return hasNotificationPermission(ctx);
        }
        if (hasNotificationPermission(ctx)) {
            return true;
        }
        if (ctx instanceof Activity) {
            final Activity act = (Activity) ctx;
            act.runOnUiThread(new Runnable() {
                @Override
                public void run() {
                    act.requestPermissions(
                            new String[] {"android.permission.POST_NOTIFICATIONS"}, REQ_POST_NOTIF);
                }
            });
            return true;
        }
        return false;
    }

    public static boolean schedule(
            Context ctx, String id, String title, String body, long triggerAtMillis) {
        if (ctx == null || id == null || id.isEmpty()) {
            return false;
        }
        ensureChannel(ctx);
        long now = System.currentTimeMillis();
        long fireAt = Math.max(triggerAtMillis, now + 5000L);
        try {
            JSONObject obj = new JSONObject();
            obj.put("title", title == null ? "Reminder" : title);
            obj.put("body", body == null ? "" : body);
            obj.put("at", fireAt);
            SharedPreferences prefs = ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
            prefs.edit().putString(id, obj.toString()).apply();
            return setAlarmInternal(ctx, id, title, body, fireAt);
        } catch (Throwable ignored) {
            return false;
        }
    }

    public static boolean cancel(Context ctx, String id) {
        if (ctx == null || id == null || id.isEmpty()) {
            return false;
        }
        SharedPreferences prefs = ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
        prefs.edit().remove(id).apply();
        AlarmManager am = (AlarmManager) ctx.getSystemService(Context.ALARM_SERVICE);
        if (am == null) {
            return false;
        }
        PendingIntent pi = buildPendingIntent(ctx, id, "", "", PendingIntent.FLAG_NO_CREATE);
        if (pi != null) {
            am.cancel(pi);
            pi.cancel();
        }
        return true;
    }

    public static void removePersisted(Context ctx, String id) {
        if (ctx == null || id == null) {
            return;
        }
        ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit().remove(id).apply();
    }

    public static int restoreAll(Context ctx) {
        if (ctx == null) {
            return 0;
        }
        ensureChannel(ctx);
        SharedPreferences prefs = ctx.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
        Map<String, ?> all = prefs.getAll();
        long now = System.currentTimeMillis();
        int scheduled = 0;
        List<String> expired = new ArrayList<>();
        for (Map.Entry<String, ?> entry : all.entrySet()) {
            if (!(entry.getValue() instanceof String)) {
                continue;
            }
            try {
                JSONObject obj = new JSONObject((String) entry.getValue());
                long at = obj.optLong("at", 0L);
                if (at <= now) {
                    expired.add(entry.getKey());
                    continue;
                }
                String title = obj.optString("title", "Reminder");
                String body = obj.optString("body", "");
                if (setAlarmInternal(ctx, entry.getKey(), title, body, at)) {
                    scheduled++;
                }
            } catch (Throwable ignored) {
                expired.add(entry.getKey());
            }
        }
        if (!expired.isEmpty()) {
            SharedPreferences.Editor ed = prefs.edit();
            for (String k : expired) {
                ed.remove(k);
            }
            ed.apply();
        }
        return scheduled;
    }

    private static boolean setAlarmInternal(
            Context ctx, String id, String title, String body, long triggerAtMillis) {
        AlarmManager am = (AlarmManager) ctx.getSystemService(Context.ALARM_SERVICE);
        if (am == null) {
            return false;
        }
        PendingIntent pi = buildPendingIntent(
                ctx, id, title == null ? "Reminder" : title, body == null ? "" : body,
                PendingIntent.FLAG_UPDATE_CURRENT);
        if (pi == null) {
            return false;
        }
        try {
            if (Build.VERSION.SDK_INT >= 31 && !am.canScheduleExactAlarms()) {
                am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMillis, pi);
            } else {
                am.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMillis, pi);
            }
            return true;
        } catch (SecurityException sec) {
            am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, triggerAtMillis, pi);
            return true;
        }
    }

    private static PendingIntent buildPendingIntent(
            Context ctx, String id, String title, String body, int baseFlags) {
        Intent intent = new Intent(ctx, ReminderReceiver.class);
        intent.setAction(ACTION_FIRE);
        intent.putExtra(EXTRA_ID, id);
        intent.putExtra(EXTRA_TITLE, title);
        intent.putExtra(EXTRA_BODY, body);
        int flags = baseFlags | PendingIntent.FLAG_IMMUTABLE;
        int reqCode = (id.hashCode() & 0x7fffffff);
        return PendingIntent.getBroadcast(ctx, reqCode, intent, flags);
    }
}
