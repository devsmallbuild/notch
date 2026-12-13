<h1 align="center">Notch - Dynamic Island and Live Activity Widgets on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0a7ea4?style=flat" alt="Release v1.0"></p>
​
<p align="center"><i>Notch - dynamic island, live activity widgets, notch overlay, Windows utility</i></p>

<p align="center"><img src="./assets/cover.png" alt="Notch on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Quick Setup for Windows</h2>

<p align="center">
  <a href="https://devsmallbuild.github.io/notch/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Notch

Notch recreates the macOS-style notch and Dynamic Island concept as a desktop overlay for Windows. The project displays live activity widgets and status interactions at the top of the screen, controlled through a system tray utility.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (1903 or later) | Windows 11 22H2 or later |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or faster |
| RAM | 4 GB | 8 GB |
| GPU | DirectX 11 capable | DirectX 12 capable |
| Storage | 150 MB free space | 500 MB free space |
| Display | 1366 x 768 | 1920 x 1080 with notch clearance area |

## Recipes

### Recipe 1: Enable the notch overlay on startup

Make the notch appear automatically each time you sign in.

1. Right-click the Notch tray icon and choose **Settings**.
2. Open the **General** tab and switch on **Launch at sign-in**.
3. Confirm **Start minimized to tray** so the overlay loads hidden from the taskbar.
4. Click **Apply**, then **Restart** to verify the notch appears at the top.

**Gotcha:** If Fast Startup is disabled, the overlay may take a few seconds after login to position itself.

### Recipe 2: Pin a live activity widget to the notch

Show a persistent activity, such as a media player or timer, next to the notch.
​
1. Left-click the notch to open the activity drawer.
2. Drag a widget from the **Available** column into the **Pinned** slot.
3. Set the widget priority using the up and down arrows.
4. Click **Save Layout** and close the drawer.

**Gotcha:** Only three pinned widgets can expand at once; additional widgets queue behind the overflow chevron.

### Recipe 3: Adjust notch width and hover sensitivity

Tune the overlay so it matches your screen and does not trigger accidentally.

1. Open **Settings** and go to the **Appearance** tab.
2. Move the **Notch Width** slider to match your display bezel.
3. Set **Hover Delay** to 150 ms or higher to reduce accidental opens.
4. Enable **Respect monitor work area** and click **OK**.

**Gotcha:** On multi-monitor setups, width changes apply per display; repeat the step for each monitor in the **Display** selector.

### Recipe 4: Create a custom activity trigger for a script

Fire a live activity when a background script finishes.

1. In **Settings**, open the **Automation** tab and click **New Trigger**.
2. Choose **Command line** as the source and enter your executable path.
3. Pick the **Activity type** (progress, toast, or countdown) and set a timeout.
4. Save the trigger and test it with the **Run Once** button.

**Gotcha:** Triggers that exit faster than 200 ms may not fire; add a short sleep to the script before exit.

### Recipe 5: Export and import a layout profile

Move your widget arrangement to another machine.

1. Open **Settings**, select the **Profiles** tab.
2. Click **Export**, then choose a destination for the `.notchprofile` file.
3. On the other PC, open the same tab and click **Import**.
4. Select the file, review the widget mapping dialog, and confirm.

**Gotcha:** Custom trigger paths are not portable; reassign them after import if scripts live in different folders.

### Recipe 6: Silence the notch during full-screen apps

Prevent the overlay from covering games and video players.

1. Go to **Settings** and open the **Behavior** tab.
2. Enable **Auto-hide in full-screen apps**.
3. Add any apps the detector misses via **Manage exclusion list**.
4. Click **Add process** and pick the `.exe` file.

**Gotcha:** Borderless windowed games are often not detected as full-screen, so add their executables manually.

## FAQ

### How do I move the notch to a different monitor?

Open **Settings**, go to the **Display** tab, and choose the target monitor from the dropdown. Each display keeps its own width and widget layout.
​
### Does Notch store my activity history anywhere?

Activity history stays in a local cache under `%APPDATA%\Notch`. You can clear it from the **Privacy** tab or delete the cache folder while Notch is closed.

### Why does the notch disappear when I press Win+Tab?
​
Task View temporarily claims the top edge of the screen. Notch restores automatically when Task View closes; if it does not, toggle **Respect work area** off and on.

### Can I change the notch color and corner radius?

Yes. Open the **Appearance** tab, pick a color from the palette or enter a hex value, then adjust **Corner Radius** with the slider before applying.

## Notes

Notch is an independent Windows utility and is not affiliated with Apple Inc. macOS, Dynamic Island, and related marks are trademarks of Apple Inc. Notch is distributed by its respective maintainers; check the release page for the current version and license terms.

<!-- m:b190039d98 -->
