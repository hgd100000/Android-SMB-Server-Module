package com.smbserver.android;

import android.os.Binder;
import android.os.IBinder;
import java.lang.reflect.Method;

/**
 * Keeps an Android Wi-Fi multicast lock held while the WSD daemon runs.
 *
 * The Android framework drops incoming multicast packets unless some process
 * holds a WifiManager.MulticastLock. This helper runs through app_process with
 * system privileges and holds the lock until the helper process is terminated.
 */
public final class WsdMulticastLock {
    private static final String TAG = "android-smb-server-wsd";
    private static final String OP_PACKAGE = "android";
    /** Keep the Binder token strongly reachable for the life of the process. */
    private static IBinder token;

    public static void main(String[] args) {
        try {
            IBinder wifiBinder = (IBinder) Class.forName("android.os.ServiceManager")
                .getMethod("getService", String.class)
                .invoke(null, "wifi");
            if (wifiBinder == null) {
                throw new IllegalStateException("wifi service unavailable");
            }
            Class<?> stub = Class.forName("android.net.wifi.IWifiManager$Stub");
            Object wifi = stub.getMethod("asInterface", IBinder.class)
                .invoke(null, wifiBinder);
            Method acquire = findAcquire(wifi.getClass());
            if (acquire == null) {
                throw new NoSuchMethodException("acquireMulticastLock");
            }
            token = new Binder();
            Object[] params;
            switch (acquire.getParameterCount()) {
                case 2:
                    params = new Object[] { token, TAG };
                    break;
                case 3:
                    params = new Object[] { token, TAG, OP_PACKAGE };
                    break;
                case 4:
                    params = new Object[] { token, TAG, null, OP_PACKAGE };
                    break;
                default:
                    throw new NoSuchMethodException("unsupported acquireMulticastLock arity");
            }
            acquire.invoke(wifi, params);
            System.out.println("SMB_WSD_LOCK_ACQUIRED uid="
                + android.os.Process.myUid() + " args=" + acquire.getParameterCount());
            System.out.flush();
            while (true) {
                try {
                    Thread.sleep(Long.MAX_VALUE);
                } catch (InterruptedException ignored) {
                    // SIGTERM/process death is the normal stop path.
                }
            }
        } catch (Throwable t) {
            t.printStackTrace();
            System.exit(1);
        }
    }

    private static Method findAcquire(Class<?> clazz) {
        for (Method method : clazz.getMethods()) {
            if (!method.getName().equals("acquireMulticastLock")) {
                continue;
            }
            int count = method.getParameterCount();
            if (count == 2 || count == 3 || count == 4) {
                return method;
            }
        }
        return null;
    }
}
