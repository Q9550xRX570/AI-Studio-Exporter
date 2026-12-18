import fs from 'node:fs';
import path from 'node:path';

const ROOT = path.resolve(import.meta.dirname, '..');
const ANDROID_ROOT = path.join(ROOT, 'src-tauri', 'gen', 'android');
const JAVA_ROOT = path.join(ANDROID_ROOT, 'app', 'src', 'main', 'java');
const MANIFEST_PATH = path.join(ANDROID_ROOT, 'app', 'src', 'main', 'AndroidManifest.xml');

function findMainActivity(dir) {
  if (!fs.existsSync(dir)) return null;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      const found = findMainActivity(full);
      if (found) return found;
    } else if (entry.name === 'MainActivity.kt') {
      return full;
    }
  }
  return null;
}

const mainActivityPath = findMainActivity(JAVA_ROOT);
if (!mainActivityPath) {
  console.error(`MainActivity.kt not found under ${JAVA_ROOT}`);
  process.exit(1);
}

const originalKt = fs.readFileSync(mainActivityPath, 'utf8');
const pkgMatch = originalKt.match(/^\s*package\s+([^\s;]+)/m);
if (!pkgMatch) {
  console.error(`Could not parse package declaration in ${mainActivityPath}`);
  process.exit(1);
}
const packageName = pkgMatch[1];

const requiredImports = [
  'import android.graphics.Color',
  'import android.os.Bundle',
  'import android.view.View',
  'import android.webkit.WebView',
  'import androidx.activity.SystemBarStyle',
  'import androidx.activity.enableEdgeToEdge',
  'import androidx.core.view.ViewCompat',
  'import androidx.core.view.WindowCompat',
  'import androidx.core.view.WindowInsetsCompat',
];
const existingImports = originalKt
  .split('\n')
  .map((l) => l.trim())
  .filter((l) => l.startsWith('import '));
const allImports = Array.from(new Set([...existingImports, ...requiredImports])).sort();

const patchedKt = `package ${packageName}

${allImports.join('\n')}

class MainActivity : TauriActivity() {
  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    webView.setBackgroundColor(Color.parseColor("#191919"))
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    val barColor = Color.parseColor("#191919")
    enableEdgeToEdge(
      statusBarStyle = SystemBarStyle.dark(barColor),
      navigationBarStyle = SystemBarStyle.dark(barColor)
    )
    super.onCreate(savedInstanceState)

    window.decorView.setBackgroundColor(barColor)
    WindowCompat.getInsetsController(window, window.decorView).apply {
      isAppearanceLightStatusBars = false
      isAppearanceLightNavigationBars = false
    }

    val rootView: View = findViewById(android.R.id.content)
    rootView.setBackgroundColor(barColor)
    ViewCompat.setOnApplyWindowInsetsListener(rootView) { view, windowInsets ->
      val bars = windowInsets.getInsets(
        WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
      )
      val ime = windowInsets.getInsets(WindowInsetsCompat.Type.ime())
      val bottom = maxOf(bars.bottom, ime.bottom)
      view.setPadding(bars.left, bars.top, bars.right, bottom)
      WindowInsetsCompat.CONSUMED
    }
    ViewCompat.requestApplyInsets(rootView)
  }
}
`;

fs.writeFileSync(mainActivityPath, patchedKt, 'utf8');
console.log(`Patched Android insets in ${path.relative(ROOT, mainActivityPath)}`);

if (fs.existsSync(MANIFEST_PATH)) {
  const manifest = fs.readFileSync(MANIFEST_PATH, 'utf8');
  if (!manifest.includes('android:windowSoftInputMode')) {
    const updatedManifest = manifest.replace(
      /<activity\b/,
      '<activity\n            android:windowSoftInputMode="adjustResize"',
    );
    fs.writeFileSync(MANIFEST_PATH, updatedManifest, 'utf8');
    console.log(`Added android:windowSoftInputMode="adjustResize" to ${path.relative(ROOT, MANIFEST_PATH)}`);
  }
}
