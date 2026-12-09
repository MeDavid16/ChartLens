# Installing ChartLens AI

## Windows 11

1. On GitHub, open the repository, click **Actions**, open the newest green run, and download **ChartLensAI-Windows** (or use the newest **Release**).
2. Unzip it. You get two files:
   - `ChartLens AI_0.1.0_x64-setup.exe` installs for your user account (no admin needed) and adds a Start menu entry.
   - `ChartLensAI-portable.exe` runs without installing.
3. The builds are not code-signed, so Windows SmartScreen will warn the first time. Click **More info → Run anyway**.
4. ChartLens uses Microsoft's WebView2, which is already part of Windows 11.

## macOS (Mac mini M4)

1. Download **ChartLensAI-macOS** from the same place and open the `.dmg`. Drag **ChartLens AI** to Applications.
2. The app is not notarized. The first time, right-click it in Applications and choose **Open**, then **Open** again. If macOS says the app is damaged, run this once in Terminal: `xattr -cr "/Applications/ChartLens AI.app"`.
3. The first capture asks for **Screen Recording** permission. Allow it in System Settings → Privacy & Security → Screen Recording, then quit and reopen ChartLens.

## First run

ChartLens shows a welcome screen with the disclaimer. Then set up AI: see [AI-SETUP.md](AI-SETUP.md).

## Where things are stored

| What | Windows | macOS |
|---|---|---|
| Settings, history, logs | `%APPDATA%\com.davidwu.chartlens` | `~/Library/Application Support/com.davidwu.chartlens` |
| API keys | Windows Credential Manager, entries named `ChartLensAI` | Keychain, entries named `ChartLensAI` |

Delete history any time in **Settings → Delete all history**. Uninstalling does not remove the data folder; delete it by hand if you want everything gone.
