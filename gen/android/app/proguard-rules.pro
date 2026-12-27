# Preserve Tessera Android host glue, GameActivity, and all JNI entrypoints.
-keep class com.tessera.** { *; }
-keepclassmembers class com.tessera.** { *; }
-keep class org.phireox.meteon.ReminderBridge { *; }
-keepclassmembers class org.phireox.meteon.ReminderBridge { *; }
-keep class org.phireox.meteon.ReminderReceiver { *; }
-keepclassmembers class org.phireox.meteon.ReminderReceiver { *; }
-keep class com.google.androidgamesdk.** { *; }
-keepclassmembers class com.google.androidgamesdk.** { *; }
-keep class androidx.activity.** { *; }
-keep class androidx.appcompat.** { *; }
-keep class androidx.core.view.** { *; }
-keepattributes *Annotation*,Signature,SourceFile,LineNumberTable
-keepclasseswithmembernames,includedescriptorclasses class * {
    native <methods>;
}
