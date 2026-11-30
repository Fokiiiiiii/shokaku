set -e
cert="$1.0"
rm -rf /data/local/tmp/ca-copy
mkdir -p /data/local/tmp/ca-copy
cp /apex/com.android.conscrypt/cacerts/* /data/local/tmp/ca-copy/
mount -t tmpfs tmpfs /system/etc/security/cacerts
cp /data/local/tmp/ca-copy/* /system/etc/security/cacerts/
cp "/sdcard/$cert" "/system/etc/security/cacerts/$cert"
chown root:root /system/etc/security/cacerts/*
chmod 644 /system/etc/security/cacerts/*
chcon u:object_r:system_file:s0 /system/etc/security/cacerts/*
mount --bind /system/etc/security/cacerts /apex/com.android.conscrypt/cacerts
for pid in $(pidof zygote zygote64); do
  nsenter --mount=/proc/$pid/ns/mnt -- /bin/mount --bind /system/etc/security/cacerts /apex/com.android.conscrypt/cacerts
done
ls /apex/com.android.conscrypt/cacerts | grep -c .
ls "/apex/com.android.conscrypt/cacerts/$cert"
