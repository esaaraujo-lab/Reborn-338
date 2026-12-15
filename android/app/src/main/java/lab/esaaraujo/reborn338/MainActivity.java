package lab.esaaraujo.reborn338;

import android.app.Activity;
import android.app.DownloadManager;
import android.content.Context;
import android.media.AudioAttributes;
import android.media.AudioFocusRequest;
import android.media.AudioManager;
import android.media.midi.MidiDevice;
import android.media.midi.MidiDeviceInfo;
import android.media.midi.MidiManager;
import android.media.midi.MidiOutputPort;
import android.media.midi.MidiReceiver;
import android.os.Environment;
import android.os.Handler;
import android.os.Looper;
import android.webkit.CookieManager;
import android.webkit.DownloadListener;
import android.webkit.URLUtil;
import android.webkit.ValueCallback;
import android.content.Intent;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

/**
 * Hybrid shell (v1): the published Reborn 338 web app inside a fullscreen
 * WebView. No native audio engine yet — the web app plays its own sound
 * (AudioWorklet) through the WebView, so JavaScript and media autoplay are
 * on. Double-tap focus mode is the web app's own touch handling; the
 * WebView passes touches through untouched.
 *
 * <p>The URL forces {@code ?skin=modern}: the code default is Modern, but a
 * saved theme or a {@code ?skin=classic} URL can leave the classic skin
 * active; the APK always opens the modern skin.
 *
 * <p>Two variants share this one activity, told apart by the package name
 * (build-apk.sh): the online APK ({@code lab.esaaraujo.reborn338}) loads the
 * live site, always current, and needs internet; the offline APK
 * ({@code lab.esaaraujo.reborn338.offline}, "Reborn 338 Offline") loads the
 * web app embedded in its assets
 * ({@code file:///android_asset/web/index.html}), so it opens without
 * internet — but its app is frozen at the build: a web deploy does not
 * reach it, only a new APK does. The offline page reads its files with
 * fetch, which the WebView only allows from file:// with file access from
 * file URLs and universal access from file URLs on.
 *
 * <p>If the system WebView cannot start (missing or disabled on the phone),
 * the app used to crash on launch with no message. Now it shows a fallback
 * screen with the cause and a button to open the app in the browser.
 */
public class MainActivity extends Activity {

    private static final String APP_URL =
            "https://esaaraujo-lab.github.io/Reborn-338/web/?skin=modern";

    // The offline variant's page: the web build embedded in the APK's assets
    // (build-apk.sh offline). The query string survives on a file:// URL:
    // the page reads ?skin=modern from location.search as usual.
    private static final String OFFLINE_URL =
            "file:///android_asset/web/index.html?skin=modern";

    private WebView webView;
    private ValueCallback<Uri[]> fileChooserCallback;
    private AudioManager audioManager;
    private AudioFocusRequest audioFocusRequest;
    private MidiManager midiManager;
    private MidiDevice midiDevice;
    private static final int FILE_CHOOSER_REQUEST = 338;

    // The offline variant is the same activity under another package
    // (lab.esaaraujo.reborn338.offline): one APK source, two apps that can
    // sit side by side on the phone.
    private boolean isOffline() {
        return getPackageName().endsWith(".offline");
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        final boolean offline = isOffline();

        try {
            webView = new WebView(this);
            setContentView(webView);
            // A DecorView só existe depois do setContentView: chamar
            // hideSystemBars antes disso derruba o app com NPE em
            // PhoneWindow.getInsetsController (crash da v1.0.1).
            hideSystemBars();

            WebSettings settings = webView.getSettings();
            settings.setJavaScriptEnabled(true);
            settings.setDomStorageEnabled(true);
            settings.setDatabaseEnabled(true);
            // The app starts its AudioContext from a tap; no gesture gate so
            // playback works after the first interaction.
            settings.setMediaPlaybackRequiresUserGesture(false);
            if (offline) {
                // The embedded page reads its files (wasm, index.json) with
                // fetch from file://: without these the WebView answers
                // every local read with a network error.
                settings.setAllowFileAccess(true);
                settings.setAllowFileAccessFromFileURLs(true);
                settings.setAllowUniversalAccessFromFileURLs(true);
            } else {
                settings.setAllowFileAccess(false);
            }
            settings.setAllowContentAccess(false);
            settings.setCacheMode(WebSettings.LOAD_DEFAULT);

            webView.setWebViewClient(new WebViewClient() {
                @Override
                public void onReceivedError(WebView view, WebResourceRequest request,
                        WebResourceError error) {
                    if (request.isForMainFrame()) {
                        if (offline) {
                            showFallback("Não consegui carregar o app embutido ("
                                    + error.getDescription()
                                    + "). Reinstale o APK.");
                        } else {
                            showFallback("Não consegui carregar o app ("
                                    + error.getDescription()
                                    + "). Verifique a internet e toque em tentar de novo.");
                        }
                    }
                }
            });
            webView.setWebChromeClient(new WebChromeClient() {
                @Override
                public boolean onShowFileChooser(WebView view,
                        ValueCallback<Uri[]> callback,
                        FileChooserParams params) {
                    if (fileChooserCallback != null) {
                        fileChooserCallback.onReceiveValue(null);
                    }
                    fileChooserCallback = callback;
                    Intent intent = params.createIntent();
                    intent.addCategory(Intent.CATEGORY_OPENABLE);
                    try {
                        startActivityForResult(intent, FILE_CHOOSER_REQUEST);
                        return true;
                    } catch (Exception e) {
                        fileChooserCallback = null;
                        return false;
                    }
                }
            });
            webView.setDownloadListener((url, userAgent, disposition, mime, length) -> {
                DownloadManager.Request request =
                        new DownloadManager.Request(Uri.parse(url));
                request.setMimeType(mime);
                request.addRequestHeader("User-Agent", userAgent);
                String cookie = CookieManager.getInstance().getCookie(url);
                if (cookie != null) {
                    request.addRequestHeader("Cookie", cookie);
                }
                request.setNotificationVisibility(
                        DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED);
                request.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS,
                        URLUtil.guessFileName(url, disposition, mime));
                DownloadManager manager =
                        (DownloadManager) getSystemService(Context.DOWNLOAD_SERVICE);
                if (manager != null) {
                    manager.enqueue(request);
                }
            });
            requestAudioFocus();
            startNativeMidi();

            if (savedInstanceState == null) {
                webView.loadUrl(offline ? OFFLINE_URL : APP_URL);
            } else {
                webView.restoreState(savedInstanceState);
            }
        } catch (Exception e) {
            showFallback("Não consegui abrir o WebView do sistema ("
                    + e.getMessage()
                    + "). Atualize o Android System WebView na Play Store e tente de novo.");
        }
    }


    private void requestAudioFocus() {
        audioManager = (AudioManager) getSystemService(Context.AUDIO_SERVICE);
        if (audioManager == null) {
            return;
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            audioFocusRequest = new AudioFocusRequest.Builder(
                    AudioManager.AUDIOFOCUS_GAIN)
                    .setAudioAttributes(new AudioAttributes.Builder()
                            .setUsage(AudioAttributes.USAGE_MEDIA)
                            .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                            .build())
                    .build();
            audioManager.requestAudioFocus(audioFocusRequest);
        } else {
            audioManager.requestAudioFocus(null, AudioManager.STREAM_MUSIC,
                    AudioManager.AUDIOFOCUS_GAIN);
        }
    }

    // Native USB/Bluetooth MIDI: every byte from the first device with an
    // output port is forwarded into the page as a `reborn-midi` CustomEvent
    // (detail = array of bytes). The web app has no Web MIDI yet, so this is
    // the bridge it will consume; nothing is faked on the audio path.
    private void startNativeMidi() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.M) {
            return;
        }
        midiManager = (MidiManager) getSystemService(Context.MIDI_SERVICE);
        if (midiManager == null) {
            return;
        }
        Handler handler = new Handler(Looper.getMainLooper());
        midiManager.registerDeviceCallback(new MidiManager.DeviceCallback() {
            @Override
            public void onDeviceAdded(MidiDeviceInfo info) {
                openMidiDevice(info);
            }

            @Override
            public void onDeviceRemoved(MidiDeviceInfo info) {
                if (midiDevice != null
                        && midiDevice.getInfo().getId() == info.getId()) {
                    try {
                        midiDevice.close();
                    } catch (Exception ignored) {
                    }
                    midiDevice = null;
                }
            }
        }, handler);
        for (MidiDeviceInfo info : midiManager.getDevices()) {
            openMidiDevice(info);
            if (midiDevice != null) {
                break;
            }
        }
    }

    private void openMidiDevice(MidiDeviceInfo info) {
        if (midiDevice != null || info.getOutputPortCount() == 0) {
            return;
        }
        midiManager.openDevice(info, device -> {
            if (device == null) {
                return;
            }
            midiDevice = device;
            MidiOutputPort port = device.openOutputPort(0);
            if (port == null) {
                return;
            }
            try {
                port.connect(new MidiReceiver() {
                    @Override
                    public void onSend(byte[] msg, int offset, int count,
                            long timestamp) {
                        StringBuilder js = new StringBuilder(
                                "window.dispatchEvent(new CustomEvent('reborn-midi',"
                                        + "{detail:[");
                        for (int i = 0; i < count; i++) {
                            if (i > 0) {
                                js.append(',');
                            }
                            js.append(msg[offset + i] & 0xff);
                        }
                        js.append("]}))");
                        runOnUiThread(() -> {
                            if (webView != null) {
                                webView.evaluateJavascript(js.toString(), null);
                            }
                        });
                    }
                });
            } catch (Exception ignored) {
            }
        }, new Handler(Looper.getMainLooper()));
    }

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == FILE_CHOOSER_REQUEST && fileChooserCallback != null) {
            Uri[] result = null;
            if (resultCode == RESULT_OK && data != null) {
                if (data.getClipData() != null) {
                    int count = data.getClipData().getItemCount();
                    result = new Uri[count];
                    for (int i = 0; i < count; i++) {
                        result[i] = data.getClipData().getItemAt(i).getUri();
                    }
                } else if (data.getData() != null) {
                    result = new Uri[] {data.getData()};
                }
            }
            fileChooserCallback.onReceiveValue(result);
            fileChooserCallback = null;
        }
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            hideSystemBars();
        }
    }

    /** Fallback screen: the cause, a button to open the app in the browser, retry. */
    private void showFallback(String message) {
        TextView text = new TextView(this);
        text.setText("Reborn 338\n\n" + message);
        text.setTextSize(18);
        text.setPadding(48, 48, 48, 48);

        Button browserButton = new Button(this);
        browserButton.setText("Abrir no navegador");
        browserButton.setOnClickListener(v -> {
            Intent intent = new Intent(Intent.ACTION_VIEW, Uri.parse(APP_URL));
            startActivity(intent);
        });

        Button retryButton = new Button(this);
        retryButton.setText("Tentar de novo");
        retryButton.setOnClickListener(v -> recreate());

        LinearLayout layout = new LinearLayout(this);
        layout.setOrientation(LinearLayout.VERTICAL);
        layout.setPadding(48, 48, 48, 48);
        layout.addView(text);
        layout.addView(browserButton);
        layout.addView(retryButton);
        setContentView(layout);
        hideSystemBars();
    }

    private void hideSystemBars() {
        // Sem DecorView não há o que esconder — sem essa guarda o
        // getInsetsController() derruba o app com NPE.
        if (getWindow().peekDecorView() == null) {
            return;
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            getWindow().setDecorFitsSystemWindows(false);
            WindowInsetsController controller = getWindow().getInsetsController();
            if (controller != null) {
                controller.hide(WindowInsets.Type.systemBars());
                controller.setSystemBarsBehavior(
                        WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            }
        } else {
            getWindow().getDecorView().setSystemUiVisibility(
                    View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                            | View.SYSTEM_UI_FLAG_FULLSCREEN
                            | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION);
        }
    }

    @Override
    protected void onSaveInstanceState(Bundle outState) {
        super.onSaveInstanceState(outState);
        if (webView != null) {
            webView.saveState(outState);
        }
    }

    @Override
    protected void onPause() {
        super.onPause();
        if (webView != null) {
            webView.onPause();
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (webView != null) {
            webView.onResume();
        }
    }

    @Override
    protected void onDestroy() {
        if (midiDevice != null) {
            try {
                midiDevice.close();
            } catch (Exception ignored) {
            }
        }
        if (audioManager != null
                && Build.VERSION.SDK_INT >= Build.VERSION_CODES.O
                && audioFocusRequest != null) {
            audioManager.abandonAudioFocusRequest(audioFocusRequest);
        }
        if (webView != null) {
            webView.destroy();
        }
        super.onDestroy();
    }

    @Override
    public void onBackPressed() {
        if (webView != null && webView.canGoBack()) {
            webView.goBack();
        } else {
            super.onBackPressed();
        }
    }
}
