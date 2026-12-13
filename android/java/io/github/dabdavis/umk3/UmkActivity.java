package io.github.dabdavis.umk3;

import android.app.AlertDialog;
import android.app.NativeActivity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.content.pm.ApplicationInfo;
import android.hardware.input.InputManager;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.system.Os;
import android.view.InputDevice;
import android.view.InputEvent;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.widget.Toast;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.ArrayList;
import java.util.List;

/**
 * The game's activity: Android's NativeActivity, which loads the game
 * (libumk3_android.so) and runs its android_main on a thread of its own, and
 * what the game needs of Java besides (app/src/android.rs is the other half):
 *
 * - every input event, handed over as it comes (native*): the window's input
 *   queue is not given to the native side (winit takes a controller's sticks
 *   for touches);
 * - the ROM set, picked in Android's file picker (pickRom) and copied into
 *   the app's own files, where the game finds it at the next start;
 * - the device's browser (openLink) and clipboard (copyText);
 * - where the game keeps its settings ($UMK3_CONFIG).
 */
public class UmkActivity extends NativeActivity {
    static {
        // the game itself, loaded here too so its native* methods resolve
        // (NativeActivity loads it again by its meta-data, the same library)
        System.loadLibrary("umk3_android");
    }

    private static final String TITLE = "Ultimate Mortal Kombat 3";
    private static final int PICK_ROM = 1;

    // android.rs
    static native void nativeTouch(int action, int id, float x, float y);
    static native void nativeKey(int code, boolean down, int repeat);
    static native void nativePadKey(int device, int code, boolean down);
    static native void nativePadAxes(int device, float lx, float ly, float rx, float ry, float hatX, float hatY, float lt, float rt);
    static native void nativePadGone(int device);
    static native void nativeRom(String paths);
    static native void nativePaused(boolean paused);

    /** When Back was last pressed: a second press soon after quits. */
    private long backAt;

    @Override
    protected void onCreate(Bundle state) {
        setenv("UMK3_CONFIG", new File(getFilesDir(), "config").getPath());
        setenv("HOME", getFilesDir().getPath());
        setenv("TMPDIR", getCacheDir().getPath());
        setenv("RUST_BACKTRACE", "1");
        // a debuggable build (build.sh --debug) takes UMK3_* settings from
        // the start's extras (a test: am start -e UMK3_ZIP /data/local/tmp/umk3.zip ...)
        Bundle extras = getIntent() != null ? getIntent().getExtras() : null;
        if ((getApplicationInfo().flags & ApplicationInfo.FLAG_DEBUGGABLE) != 0 && extras != null) {
            for (String k : extras.keySet()) {
                if (k.startsWith("UMK3_")) {
                    setenv(k, String.valueOf(extras.get(k)));
                }
            }
        }
        super.onCreate(state);
        // every input event comes to dispatch* (android.rs says why)
        getWindow().takeInputQueue(null);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        immersive();
    }

    private static void setenv(String name, String value) {
        try {
            Os.setenv(name, value, true);
        } catch (Exception e) {
            android.util.Log.w("umk3", "setenv " + name + ": " + e);
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        nativePaused(false);
        getSystemService(InputManager.class).registerInputDeviceListener(devices, null);
        immersive();
    }

    @Override
    protected void onPause() {
        nativePaused(true);
        getSystemService(InputManager.class).unregisterInputDeviceListener(devices);
        super.onPause();
    }

    /** The activity gone: the process with it (the game's event loop is made once a process). */
    @Override
    protected void onDestroy() {
        super.onDestroy();
        System.exit(0);
    }

    @Override
    public void onWindowFocusChanged(boolean has) {
        super.onWindowFocusChanged(has);
        if (has) {
            immersive();
        }
    }

    /** The whole screen the game's: the system's bars hidden, a swipe shows them a moment. */
    @SuppressWarnings("deprecation")
    private void immersive() {
        if (Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
            WindowInsetsController c = getWindow().getInsetsController();
            if (c != null) {
                c.hide(WindowInsets.Type.systemBars());
                c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            }
        } else {
            getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN);
        }
        // (The picture into a display's cut-out too.)
        if (Build.VERSION.SDK_INT >= 28) {
            WindowManager.LayoutParams lp = getWindow().getAttributes();
            lp.layoutInDisplayCutoutMode = WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            getWindow().setAttributes(lp);
        }
    }

    // ---- input

    @Override
    public boolean dispatchTouchEvent(MotionEvent e) {
        switch (e.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
            case MotionEvent.ACTION_POINTER_DOWN: {
                int i = e.getActionIndex();
                nativeTouch(0, e.getPointerId(i), e.getX(i), e.getY(i));
                break;
            }
            case MotionEvent.ACTION_MOVE:
                for (int i = 0; i < e.getPointerCount(); i++) {
                    nativeTouch(1, e.getPointerId(i), e.getX(i), e.getY(i));
                }
                break;
            case MotionEvent.ACTION_UP:
            case MotionEvent.ACTION_POINTER_UP: {
                int i = e.getActionIndex();
                nativeTouch(2, e.getPointerId(i), e.getX(i), e.getY(i));
                break;
            }
            case MotionEvent.ACTION_CANCEL:
                for (int i = 0; i < e.getPointerCount(); i++) {
                    nativeTouch(3, e.getPointerId(i), e.getX(i), e.getY(i));
                }
                break;
            default:
                break;
        }
        return true;
    }

    private static boolean fromPad(InputEvent e) {
        int s = e.getSource();
        return (s & InputDevice.SOURCE_GAMEPAD) == InputDevice.SOURCE_GAMEPAD || (s & InputDevice.SOURCE_JOYSTICK) == InputDevice.SOURCE_JOYSTICK;
    }

    @Override
    public boolean dispatchGenericMotionEvent(MotionEvent e) {
        // a controller's sticks, hat and triggers, all of them each time
        if ((e.getSource() & InputDevice.SOURCE_JOYSTICK) == InputDevice.SOURCE_JOYSTICK && e.getActionMasked() == MotionEvent.ACTION_MOVE) {
            InputDevice d = e.getDevice();
            // the right stick on Z and RZ, or on RX and RY where there is no RZ
            boolean rz = d == null || d.getMotionRange(MotionEvent.AXIS_RZ, e.getSource()) != null;
            nativePadAxes(e.getDeviceId(),
                    e.getAxisValue(MotionEvent.AXIS_X), e.getAxisValue(MotionEvent.AXIS_Y),
                    e.getAxisValue(rz ? MotionEvent.AXIS_Z : MotionEvent.AXIS_RX), e.getAxisValue(rz ? MotionEvent.AXIS_RZ : MotionEvent.AXIS_RY),
                    e.getAxisValue(MotionEvent.AXIS_HAT_X), e.getAxisValue(MotionEvent.AXIS_HAT_Y),
                    Math.max(e.getAxisValue(MotionEvent.AXIS_LTRIGGER), e.getAxisValue(MotionEvent.AXIS_BRAKE)),
                    Math.max(e.getAxisValue(MotionEvent.AXIS_RTRIGGER), e.getAxisValue(MotionEvent.AXIS_GAS)));
            return true;
        }
        return super.dispatchGenericMotionEvent(e);
    }

    /** The system's keys: the volume, the call keys, the camera, the assistant. */
    private static boolean systems(int code) {
        switch (code) {
            case KeyEvent.KEYCODE_VOLUME_UP:
            case KeyEvent.KEYCODE_VOLUME_DOWN:
            case KeyEvent.KEYCODE_VOLUME_MUTE:
            case KeyEvent.KEYCODE_HEADSETHOOK:
            case KeyEvent.KEYCODE_CAMERA:
            case KeyEvent.KEYCODE_ASSIST:
            case KeyEvent.KEYCODE_SEARCH:
                return true;
            default:
                return false;
        }
    }

    @Override
    public boolean dispatchKeyEvent(KeyEvent e) {
        int code = e.getKeyCode();
        if (systems(code)) {
            return super.dispatchKeyEvent(e);
        }
        boolean down = e.getAction() == KeyEvent.ACTION_DOWN;
        if (fromPad(e) && (KeyEvent.isGamepadButton(code) || code == KeyEvent.KEYCODE_DPAD_UP || code == KeyEvent.KEYCODE_DPAD_DOWN
                || code == KeyEvent.KEYCODE_DPAD_LEFT || code == KeyEvent.KEYCODE_DPAD_RIGHT)) {
            nativePadKey(e.getDeviceId(), code, down);
            return true;
        }
        // Back (a gesture, the key, a remote's): pressed twice, the game's Escape, which quits
        if (code == KeyEvent.KEYCODE_BACK) {
            if (down && e.getRepeatCount() == 0) {
                long now = android.os.SystemClock.uptimeMillis();
                if (now - backAt < 2000) {
                    nativeKey(KeyEvent.KEYCODE_ESCAPE, true, 0);
                    nativeKey(KeyEvent.KEYCODE_ESCAPE, false, 0);
                } else {
                    backAt = now;
                    Toast.makeText(this, "Back again to quit", Toast.LENGTH_SHORT).show();
                }
            }
            return true;
        }
        if (e.getAction() == KeyEvent.ACTION_DOWN || e.getAction() == KeyEvent.ACTION_UP) {
            nativeKey(code, down, e.getRepeatCount());
        }
        return true;
    }

    private final InputManager.InputDeviceListener devices = new InputManager.InputDeviceListener() {
        @Override
        public void onInputDeviceAdded(int id) {}

        @Override
        public void onInputDeviceChanged(int id) {}

        @Override
        public void onInputDeviceRemoved(int id) {
            nativePadGone(id);
        }
    };

    // ---- the ROM set

    /** The game asks for its ROM set (android::pick_rom); `note` says why it asks again. */
    public void pickRom(final String note) {
        runOnUiThread(() -> new AlertDialog.Builder(this)
                .setTitle(TITLE)
                .setMessage((note != null ? note + "\n\n" : "")
                        + "The game needs your own MAME ROM set of Ultimate Mortal Kombat 3 (umk3.zip, revision 1.2). Choose it next; of a split set, choose umk3.zip and mk3.zip together.\n\nIt is copied into the app and read only here.")
                .setCancelable(false)
                .setPositiveButton("Choose", (d, w) -> openPicker())
                .setNegativeButton("Quit", (d, w) -> nativeRom(null))
                .show());
    }

    private void openPicker() {
        Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT);
        i.addCategory(Intent.CATEGORY_OPENABLE);
        // (A zip's type is not always said: any file.)
        i.setType("*/*");
        i.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
        try {
            startActivityForResult(i, PICK_ROM);
        } catch (Exception e) {
            pickRom("This device has no file picker (" + e.getMessage() + ").");
        }
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (request != PICK_ROM) {
            return;
        }
        final List<Uri> uris = new ArrayList<>();
        if (result == RESULT_OK && data != null) {
            if (data.getClipData() != null) {
                for (int k = 0; k < data.getClipData().getItemCount(); k++) {
                    uris.add(data.getClipData().getItemAt(k).getUri());
                }
            } else if (data.getData() != null) {
                uris.add(data.getData());
            }
        }
        if (uris.isEmpty()) {
            pickRom(null);
            return;
        }
        // copied off the UI thread: the app's own files, the game's from now on
        final Toast copying = Toast.makeText(this, "Copying the ROM set…", Toast.LENGTH_SHORT);
        copying.show();
        new Thread(() -> {
            File dir = new File(getFilesDir(), "roms");
            dir.mkdirs();
            File[] old = dir.listFiles();
            if (old != null) {
                for (File f : old) {
                    f.delete();
                }
            }
            StringBuilder paths = new StringBuilder();
            try {
                for (int k = 0; k < uris.size(); k++) {
                    File to = new File(dir, k + ".zip");
                    try (InputStream in = getContentResolver().openInputStream(uris.get(k)); OutputStream out = new FileOutputStream(to)) {
                        if (in == null) {
                            throw new java.io.FileNotFoundException("it cannot be opened");
                        }
                        byte[] buf = new byte[256 * 1024];
                        int n;
                        while ((n = in.read(buf)) > 0) {
                            out.write(buf, 0, n);
                        }
                    }
                    if (paths.length() > 0) {
                        paths.append(',');
                    }
                    paths.append(to.getPath());
                }
                nativeRom(paths.toString());
            } catch (Exception e) {
                runOnUiThread(() -> pickRom("The file could not be read (" + e.getMessage() + ")."));
            }
        }, "rom copy").start();
    }

    // ---- the rest the game asks for

    /** A web page opened from the game (android::open_link): the device's browser. */
    public void openLink(final String url) {
        runOnUiThread(() -> {
            try {
                startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
            } catch (android.content.ActivityNotFoundException e) {
                Toast.makeText(this, url, Toast.LENGTH_LONG).show();
            }
        });
    }

    /** Text to the clipboard (android::copy_text: an invite link). */
    public void copyText(final String text) {
        runOnUiThread(() -> {
            ClipboardManager c = getSystemService(ClipboardManager.class);
            if (c != null) {
                c.setPrimaryClip(ClipData.newPlainText("UMK3", text));
            }
        });
    }

    /** Why the game cannot go on (android::fatal): closing the message ends the app. */
    public void fatal(final String why) {
        runOnUiThread(() -> new AlertDialog.Builder(this)
                .setTitle(TITLE)
                .setMessage(why)
                .setCancelable(false)
                .setPositiveButton("Close", (d, w) -> {
                    finish();
                    System.exit(0);
                })
                .show());
    }

    /** The run ended (android_main's end): the activity with it. */
    public void exitGame() {
        runOnUiThread(this::finish);
    }
}
