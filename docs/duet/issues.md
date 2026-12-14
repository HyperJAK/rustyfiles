# Upstream issues: outcome of each

Every open issue of gelenmedya/rustyfiles as of 14 Dec 2026 and what this fork did about it. "fixed" and "built" are changes in this fork; "fixed upstream already" means upstream main had the fix but the issue was still open; "left" says why it was not done (most need a log or a test on Windows). Nothing here was run in the app.

| # | Type | Area | Open PR | Status | Title |
|---|---|---|---|---|---|
| 26 | question | meta |  | question, nothing to change | Windows 10: how does rustyfiles work for you? |
| 153 | bug | view |  | left: the caret and the scrolling of the rename box are drawn by gpui-kit's input (a registry crate we may not patch); rtl.rs only paints the selection. Needs the toolkit to place the caret by bidi runs and to scroll by it; not reproducible here | Rename box: caret gets stuck and text doesn't scroll when typing in RTL |
| 192 | feature | view |  | built: Recycle Bin row/thumbnail size (4 steps, menu Size + Ctrl+wheel, default unchanged); a grid view of the bin is not built; untested in the app | View of bin content |
| 217 | bug | net |  | cannot do: a Wi-Fi AV receiver appearing and disappearing needs that device on the network to see which discovery drops it | Intermittenly detects the connected device, it repeatedly appears and disappears |
| 221 | bug | net |  | fixed upstream already (see the issue 221 note in folder_view.rs), issue just not closed | Cannot copy files from android smartphone, and file path is not shown fully either |
| 223 | bug | net |  | fixed upstream already (see the issue 223 note in ops.rs), issue just not closed | FTP — files previewed by double clicking but cannot be copied or moved |
| 285 | feature | menu | #1291 #2030 | fixed: upstream PR #2030 | Customize file/folder context menu |
| 353 | bug | dock |  | left: no hook of ours takes Win+Left/Right; cause not found, needs repro on Win11 | Dock/desktop breaks windows snap Windows 11 |
| 568 | feature | view |  | fixed upstream already (see the issue 568 note in folder_view.rs), issue just not closed | Folder size not displayed |
| 589 | bug | dialog | #2378 | fixed: upstream PR #2378 | When set as default, open/save dialog stops working on some programs |
| 591 | bug | shell |  | left: HyperGlass shows black on this setup; the engine already falls back and retries (glass_watch, rf-glass retry), the black frame needs a repro on the user's GPU/Windows 10 to find the cause | Windows Remote Desktop Connection |
| 615 | bug | ops |  | fixed: new off-by-default switch lets Windows do Ctrl+V paste so TeraCopy can take it; drag and drop unchanged; untested in the app | Disabling "fast file operations" in Rusty does not mean that the system takes control of them. |
| 619 | bug | dock |  | left: first menu level is an unowned popup GPUI activates at creation; fix needs owner support in the GPUI fork | Taskbar icon briefly flickers and loses active focus indicator on right-click |
| 639 | bug | preview |  | cannot do: needs Windows with those library/known folders to see which icon source (desktop.ini, shell, theme) each view uses; screenshots alone do not show the cause | [Bug Report] Inconsistent and low-quality folder icons between folder/file view and folder Properties |
| 674 | bug | perf |  | fixed upstream already (see the issue 674 note in drag_object_cost.rs), issue just not closed | Lag/Hanging when selecting thousands or tens of thousands of file and moving them by dragging with mouse. |
| 689 | feature | dock |  | fixed upstream already (see the issue 689 note in model.rs), issue just not closed | PWA icons on Dock |
| 735 | bug | dialog |  | built: per-app list in Settings (empty by default) shows rustyfiles' dialog even when the app adds its own controls; untested in the app | Edge Open dialog falls back to Windows dialog: customized=true in dialog.log |
| 755 | bug | view |  | fixed upstream already (see the issue 755 note in folder_view.rs), issue just not closed | [Bug Report] Use the Same Layout & Sorting in All Folders isn't Working |
| 768 | bug | dock |  | fixed upstream already (see the issue 768 note in win.rs), issue just not closed | Not all tray icons shown in `rustyfiles` tray on expand |
| 782 | bug | integ |  | left: WPS-only launch failure, no cause found in the code, needs a Windows repro | [Bug] WPS Office "Open file location" fails with "Windows cannot access the specified device, path or file" when "Set as default file manager" is enabled |
| 784 | feature | preview |  | built: off-by-default setting hides the preview pane's hash button (scroll bug already gone since hashes moved to Properties); choosing hash kinds and a draggable picture height not done | Configurable hash calculation and resizable preview pane layout |
| 797 | bug | view |  | fixed upstream already (commit 85e3d66c), issue just not closed | [Bug Report] File and folder names are excessively truncated in list view |
| 817 | not actionable | meta |  | cannot do: not a code problem | Kaspersky Premium detects Rusty Files as a virus and nuked both Rusty and Windows Explorer |
| 826 | feature | menu |  | built: Open with > "Choose a program and remember it…" opens the file and keeps the program for that extension (Settings > File types, double click unchanged), untested in the app | Remember previously selected applications in the Open with menu |
| 841 | bug | view |  | fixed upstream already (commit 0f6ab38c), issue just not closed | [Bug Report] Font size is rendered smaller than the configured setting in Grid View |
| 845 | bug | view |  | left: needs the Morisawa OTF fonts to reproduce; rows are sized from the line height and GPUI clips both axes of an overflow-hidden box, so a fix (line height from the font's ascent and descent) can't be checked without them | [Bug Report] Bottom part of text is clipped when using certain OTF fonts (e.g., Morisawa CJK fonts) |
| 860 | bug | dock |  | fixed: a running pinned app (Excel) read the jump list by its program; the pin shortcut's app id is now used, untested in the app | issue with excel |
| 870 | bug | ops |  | fixed upstream already (see the issue 870 note in recycle_view.rs), issue just not closed | [Bug Report] Recycle Bin items removal shows empty dialog |
| 895 | bug | view |  | fixed: address bar counts CJK letters twice as wide when folding a long path, so the open folder is not cut (drive still never folded; untested in the app) | Incomplete display issue in the tab address bar |
| 903 | bug | net |  | fixed upstream already (see the issue 903 note in engine_guard.rs), issue just not closed | Delete massive images from a smartphone by usb crashes the engine |
| 912 | bug | dock | #2181 | fixed: the pinned-not-running launchers now go left on every monitor's dock (idea of PR #2181 without its new settings), untested in the app | Dock：“未运行的固定应用放左侧”设置仅在一个显示器上生效 |
| 918 | bug | menu |  | already fixed: VS Code sparse-package commands are read by pkgverbs from the WindowsApps manifest (issue 1514 fix); Quick Share not checkable without Windows, untested in the app | [Bug] Some Windows 11 packaged context menu commands (IExplorerCommand) are missing (e.g., VS Code, Quick Share) |
| 923 | bug | view |  | left: needs a repro on Windows 11; the second, dead set of caption buttons is Windows drawing its own frame under ours, and the report gives no settings or backdrop to find which path does it | smallbug |
| 949 | bug | shell |  | left: report is screenshots only with no text, nothing to reproduce from | 关闭Windows自带桌面就会黑屏 |
| 952 | bug | ops |  | fixed: new off-by-default switch empties the bin with our parallel delete, Windows empties the rest; untested in the app | Clearing the recycle bin through the Windows resource manager is slow. |
| 968 | bug | perf |  | cannot do: cause is in the gpui-pre-windows renderer, an outside git dependency | Low frame rate when window is maximized/fullscreen on 319 Hz external monitor |
| 990 | bug | view |  | fixed upstream already (see the issue 990 note in workspace.rs), issue just not closed | It looks like a line is missing from the top of the software window. |
| 992 | feature | search | #993 | fixed: upstream PR #993 | Indexing progress in the search settings: "indexing… (N entries)" while a drive builds |
| 1015 | feature | view |  | left: too large: a free grid of many panes means a new layout model for the window (panes, focus, tabs and sessions all assume one or two panes) | 能否支持多宫格栏位自由排列的功能 |
| 1022 | feature | dialog | #1038 | built: placement choice (center / top-left of the app's monitor), from upstream PR #1038; the monitor part was already fixed in picker.rs; untested in the app | Fix Open/Save dialog positioning on secondary monitors and add configurable dialog placement |
| 1090 | bug | integ |  | left: blank share sheet, no cause found in share.rs, needs a repro | [Bug]: Share dialog opens as an empty/blank blurred overlay when sharing a file |
| 1116 | bug | dock |  | fixed: the Dock page now says the Dock keeps running while rustyfiles is the Windows shell and how to really turn it off (the shell host holds the switch on, issue 1085); black desktop part not reproduced | Dock problem |
| 1118 | feature | archive |  | built: an archive inside an archive is extracted to temp and browsed (first version: temp path in the address bar, edits don't go back); untested in the app | Cannot see files in nested compressed files |
| 1146 | bug | view |  | fixed upstream already (see the issue 1146 note in folder_view.rs), issue just not closed | [Bug report] Prevent text from shifting when renaming a file or folder |
| 1149 | design thread | dialog |  | cannot do: legacy Win32 dialog hooking needs an injector, a highest-privilege scheduled task and IAT patching in other processes; far too large and risky for a batch | [Discussion] Open/Save dialogs: review timing for #1092, and a default-off experiment for legacy Win32 dialog APIs |
| 1151 | feature | archive |  | built: right click on a folder converts its pictures (top level only, kept defaults); AVIF and quality were already there; untested in the app | [Feature] Enhance image conversion: add AVIF support, batch folder conversion via context menu, and custom compression level |
| 1155 | design thread | view | #1219 | fixed: upstream PR #1219 | Disk usage: measured MFT against the walk; the MFT wins only on hard disks |
| 1156 | design thread | shell |  | left: design thread for a Task Manager add-on in its own repository; nothing to change in this code yet | Task Manager add-on (#1096): how it plugs in, before I write much |
| 1165 | bug | preview |  | built: off-by-default setting shows PDFs in the preview pane with DirectLook's own viewer (Windows PDF engine) instead of Edge's handler, so Edge's signature bar is gone; untested in the app | Signed PDF: Edge's signature bar spills over the page in a narrow preview pane |
| 1190 | feature | dialog |  | built: same change as #735 (add EXCEL.EXE to the new list); Excel's own controls keep their defaults; untested in the app | Support for customized Open/Save dialogs (Microsoft Excel) |
| 1192 | feature | net |  | fixed upstream already (see the issue 1192 note in folder_view.rs), issue just not closed | No file thumbnails/previews shown for connected phones |
| 1202 | feature | archive |  | fixed upstream already (see the issue 1202 note in keys.rs), issue just not closed | Converter step 2: sound files (MP3, M4A, FLAC, WAV) in pure Rust |
| 1204 | not actionable | meta |  | cannot do: not a code problem | rustyfiles.org is NOT ours: it spreads malware |
| 1206 | bug | net |  | fixed upstream already (see the issue 1206 note in drives.rs), issue just not closed | [Bug] Empty slots on multi-card USB readers appear in sidebar with "Could not be opened: The drive is not ready" |
| 1213 | bug | view |  | left: needs a repro with the dock and a borderless game; the delay is in how the dock and the Start menu hand focus back, which can't be observed here | Fullscreen and borderless problem. |
| 1225 | bug | archive |  | left: split password-protected RAR checksum error; can't reproduce without the archive and the RAR engine is the external rarchive crate | error while extracting a file from 6 rar parts |
| 1230 | feature | search |  | already fixed: hidden folders searched with Show hidden (quick_search.rs INCLUDE_HIDDEN), recent items removable/clearable, Excluded folders list in Settings > index | HyperSearch: Missing search results, configurable indexing exclusions, and recent items management |
| 1252 | bug | shell |  | already fixed: 43d13e2e hides Windows' Pin to Start from the menu (it never pins when run outside Explorer); pinning folders to our Start is not offered | Pin to Start Menu |
| 1261 | feature | view |  | fixed upstream already (see the issue 1261 note in prop_cols.rs), issue just not closed | User-added columns in the details view can't be rearranged |
| 1267 | bug | menu |  | fixed: picker context menu Open opens files in their program instead of picking, untested in the app | [Bug report] Context menu Open action selects the file instead of opening it in the associated application |
| 1271 | bug | menu |  | fixed upstream already (commit cd5d4823), issue just not closed | 属性显示问题 |
| 1273 | bug | shell |  | already fixed: 5308db07 a right click on the Start logo opens its menu in its own pop-up instead of in the Start panel | 右键开始图标会同时弹出开始菜单和快捷功能列表 |
| 1274 | feature | shell |  | left: desktop fences/partitions like DeskBox are a new desktop subsystem, far too large for this batch | 桌面分区/窗格功能 |
| 1289 | bug | menu |  | fixed upstream already (see the issue 1289 note in shell.rs), issue just not closed | Properties → Change shows a Windows Settings prompt instead of the Open With picker |
| 1292 | bug | ops |  | fixed: big files to HDD or USB/SD copied unbuffered so the speed is the disk's; untested in the app | Incorrect file transfer speed |
| 1296 | bug | dock |  | left: IME box and UAC prompt reports, no repro or log, cause not found | dock模式的bug：输入法候选框无法显示，无法确认管理员权限选框 |
| 1301 | question | meta |  | question, nothing to change | Looking forward to the revision |
| 1306 | bug | view | #2165 | fixed upstream already (see the issue 1306 note in folder_view.rs), issue just not closed | Column view: long names are cut off with no way to widen columns, and right-click does nothing in an inactive column |
| 1307 | feature | view |  | built: Background picture > Place (whole window default, file list bottom right, file list middle), kept to proportions (untested in the app) | Optional background image behind the file list |
| 1314 | bug | view |  | fixed: names scale with Text size under File Explorer's measures (grid part fixed earlier by 841); untested in the app | Text size does't work in Grid view (The filename below Icon is fixed fontsize) |
| 1333 | bug | shell |  | cannot do: Windows (UIPI) gives a non-elevated keyboard hook no keys while an elevated window is in front; running the shell elevated would elevate every program it starts, and uiAccess needs a signed install in Program Files | [Bug]rustfiles在权限未提升运行，且当权限提升的窗口活动时，快捷键均失效，无法返回桌面，开始菜单会变回原生开始 |
| 1336 | bug | shell |  | fixed upstream already (see the issue 1336 note in own_pins.rs), issue just not closed | Not all pinned start menu items are displayed |
| 1341 | bug | net |  | cannot do: MTP transfer speed needs an Android phone over USB to measure against Explorer | Bug Report: Extremely Slow MTP File Transfers Compared to Windows File Explorer |
| 1342 | bug | perf | #1827 | fixed: first tiles of an opened folder at normal priority, decoded in-process (port of PR #1827), untested in the app | Bug Report: High Resource Consumption and Slow Thumbnail / File Preview Generation |
| 1362 | design thread | linux | #2721 | fixed: upstream PR #2721 | Linux (GPUI) port progress on branch port/linux |
| 1377 | design thread | shell |  | left: design thread for a screen recorder add-on in its own repository; nothing to change in this code yet | Screen recorder as an add-on: how it plugs in, before I write much |
| 1379 | design thread | net | #1716 | already fixed: SFTP servers browse as folders in a tab (rf_win::sftp, commit 1fc79e63) | SFTP: a server opened as a folder in a tab, before I start |
| 1389 | bug | dock |  | fixed: a reserved band that was given up on after 3 re-asserts is tried again on display change / resume, untested in the app | Dock overlaps maximized applications on second screen when it turns on back from screensaver despite reserved space |
| 1390 | bug | shell |  | left: PowerToys OCR overlay misbehaves in shell mode; no cause visible in our code, needs a repro with PowerToys | Win+Shift+T 无法正常响应 |
| 1408 | bug | ops |  | fixed: same change as 1292 (100 % now means written to the disk); untested in the app | The progress bar shows 100% even though data is still being copied |
| 1411 | bug | perf |  | left: drag image is moved by Windows' drop helper in the gpui fork; the app's drag handlers are cheap | The drag picture lags and stutters over rustyfiles windows |
| 1414 | bug | ops |  | fixed: app theme set before Windows' file-engine and empty-bin questions; untested in the app | [Bug report] Modal popup does not follow dark mode when deleting files or emptying the Recycle Bin |
| 1416 | bug | view |  | left: needs a repro; the settings description is folded by measuring its lines at layout (settings_view.rs desc_view) and no path that overcounts two-line texts was found without the app; the cut without "…" is by design at a full stop | Long descriptions are shortened, even when they aren't actually that long. |
| 1422 | bug | integ |  | fixed: Save dialog says when you may not save in the folder; free space not checked, untested in the app | [Bug report] The ZIP attachment is not saved due to insufficient permissions or space, but no error message is shown |
| 1443 | bug | shell |  | fixed: opaque Status Center and flyout cards are square on Windows 10, where the window corners were white; untested in the app | Status center white corners |
| 1444 | feature | archive |  | already fixed: JPEG is a picture target in rf-convert (PictureFormat::Jpeg) and in the convert menu | Nuevo formato de conversión para imagenes |
| 1463 | bug | preview |  | cannot do: DirectLook falling behind other windows despite "always on top" needs a Windows repro of the z-order; log link not readable here | directlook overlay layers not propered |
| 1465 | bug | menu |  | left: the screenshot in the issue is the only description and I can't read which rows are meant; single shell commands can already be hidden under Settings, so this may already be covered | 部分右键菜单还是无法在设置里关闭 |
| 1466 | bug | i18n |  | fixed upstream already (see the issue 1466 note in hover_tip.rs), issue just not closed | 中文界面被截断 |
| 1468 | bug | shell |  | left: WeCom (Enterprise WeChat) problem in shell mode; could not find a cause in the code, needs a repro with WeCom | 开启dock，打开企业微信后，最小化/关闭企业微信，再按win键，会弹出windows菜单，而不是rustyfiles菜单。 |
| 1473 | bug | view |  | fixed: Pin to Quick access on a Home Recent folder now pins it in rustyfiles' Quick access (plus own Pin item); untested in the app | Can't Pin the folder to Quick Access from recent |
| 1475 | bug | shell |  | fixed: Alt+F4 on the focused rustyfiles desktop opens Explorer's Shut Down dialog (dock mode) or the system menu with power items (shell mode); untested in the app | 开启dock，无法使用alt+F4进行关机，没有弹窗 |
| 1485 | bug | shell |  | built: new Dock setting (off) "Alt+Tab opens over full-screen programs too"; by default a full-screen program keeps Windows' Alt+Tab on purpose; untested in the app | Alt+Tab in a fullscreen game opens Windows old Alt+Tab instead of rustyfiles switcher |
| 1486 | bug | dock | #1497 | fixed: upstream PR #1497 | Dock sometimes floats above its reserved bottom work-area space after restarting Windows |
| 1489 | bug | integ |  | already fixed: Office adds its own dialog controls so it gets Windows' dialog; the per-app list (#735) can name Office apps | After it is set as the system default file manager, the system’s native Explorer is still loaded in some scenarios |
| 1491 | bug | view |  | left: current code keeps a folded section's heading drawn (workspace.rs sidebar_fold, pinned and drives); found no path that drops it, needs a repro | Sidebar group headers (Pinned/Drives) vanish when collapsed, so row positions shift under the cursor |
| 1493 | bug | dock |  | left: screenshot only, no steps or version | Original taskbar apppear when Rust is default |
| 1498 | bug | ops |  | fixed upstream already (see the issue 1498 note in fastcopy.rs), issue just not closed | No copy progress when copying to root of Windows Partition |
| 1500 | bug | dock |  | already fixed: 37446c48 (tray host answers Shell_NotifyIconGetRect by default, issue 1424); Tauri tray-icon apps such as Clash Verge and RustDesk drop clicks when that call fails, untested in the app | 右下角的图标，单击之后没有反应 |
| 1508 | bug | view |  | fixed: adaptive grid for folders whose files are all pictures/videos, even 2-3 (min-4 rule kept for mixed); untested in the app | Adaptive layout fails to auto set folder view to grid when there is only a few photos or videos (2 or 3 files) |
| 1524 | feature | ops |  | built: off-by-default switch asks name clashes in a dialog window | Overwrite raise a dialog |
| 1528 | bug | view |  | fixed: hover card size without the byte count; cut-off height and right padding were already fixed (1d89733b, 2e21b8ea, 7244d57d) | File tooltip do not display full |
| 1529 | bug | view |  | fixed: tab strip only as high as its tabs unless reaching the top; 40 px drag room kept after "+" (untested in the app) | Cannot drag window when tab bar is full; tabs_reach_top = false has no effect when maximized (Windows 10) |
| 1533 | feature | integ |  | left: unknown how filee integrates, nothing to build from | rustyfiles with filee |
| 1536 | bug | view |  | fixed: Folders first switch now rewrites remembered layouts and open lists; untested in the app | Order close dir first useless |
| 1537 | question | integ |  | question, nothing to change | How to close replace explorer.exe ? |
| 1546 | bug | dock |  | fixed: a second Chrome profile could not be pinned (matched the first profile's pin by program); pins keep the window app id and take their own id's windows first, untested in the app | Too many issues |
| 1630 | bug | search | #1958 | fixed: upstream PR #1958 | Indexer: unjoined rf-indexer threads race on .tmp and .rfidx writes |
| 1633 | bug | view | #1646 | fixed: upstream PR #1646 | Tags: detached tags::update threads race and transient read locks wipe TagStore |
| 1644 | feature | dock |  | built: fourth "which monitor shows which apps" choice, pins on main screen only, untested in the app | [Enhancement] Dock: show the pinned apps on the main monitor only, and only each monitor's own running apps on the other Docks |
| 1645 | feature | archive |  | built: switch (off by default) to mount an .iso on double click via Windows' Mount verb; Mount was already in the right-click menu; untested in the app | ISOS |
| 1649 | feature | archive |  | built: same change as #1645; untested in the app | montar .iso en el sistema. |
| 1651 | not actionable | meta |  | cannot do: not a code problem | it destroyed my pc pls help |
| 1652 | bug | integ |  | left: registry-corrupt error comes from Windows' own launch, no log to find the cause | [Windows 11] Opening images fails with "The configuration registry database is corrupt" error |
| 1655 | bug | integ |  | built: off-by-default switch opens archives in the program Windows has for them, untested in the app | Opening Zip Files with default app broken |
| 1663 | question | meta |  | question, nothing to change | 升级到最新版 后无法使用了 |
| 1666 | bug | menu |  | fixed: share on a server page gets "Map network drive…" with the address prefilled (WNetConnectionDialog1, read-only path); editing a mapped drive's address not done, untested in the app | Right-click menu issues with mapped network drives |
| 1669 | bug | integ |  | left: Win+E hook is already reinstalled when dropped (issues 44, 925, canary); no cause without a repro | 设为默认文件管理器后，关闭窗口几分钟后win+e还是换起系统默认文件管理器。开启“关闭窗口后再后台运行”也没用 |
| 1677 | design thread | net | #1893 | built: read-only adb:// browsing of Android phones through the local ADB server, off by default (from PR #1893); copy/move and live device list left, untested in the app | ADB: browsing an Android phone as a folder in a tab (adb://), before I start |
| 1683 | bug | shell |  | fixed: the LE Audio filter's address is read and an LE Audio output counts as music, so the headset gets its headphone icon and voice/music; the LE filter id format is assumed; untested in the app | Control Centre: Bluetooth 5.2 dual-mode headphones show generic icon and miss 'voice, music' status |
| 1685 | feature | view |  | built: List icon size and row spacing choices in Settings > Layout (defaults unchanged); untested in the app | A suggestion about list mode |
| 1686 | bug | shell |  | left: Visual Studio debugging problem under the shell; needs a repro, no cause found from the code | Right-click menu in the Start menu does not pop up |
| 1687 | feature | menu |  | left: sizeable feature with design choices for the owner (usage file, time decay, per-file-type ranking, reset button); program commands can already be moved into the main menu by hand under Settings | [Feature Request] Auto-pin the most-used context-menu items, with no list to maintain |
| 1689 | bug | integ |  | left: Explorer flash from notifications happens before rustyfiles gets the folder; icon is a branding request | Windows Explorer briefly flashes before RustyFiles opens from system notifications + app icon feedback |
| 1700 | feature | view |  | fixed upstream already (see the issue 1700 note in folder_view.rs), issue just not closed | File/folder renaming input box |
| 1701 | feature | ops |  | already fixed: right-button drop menu (commit 61577c28, discussion 528) and its closing (PR #2726, issue 2714) | Right-clicking |
| 1703 | bug | dock |  | fixed: the hover preview waits until an auto-hide slide has finished before it is placed, untested in the app | Priview on the dock |
| 1705 | bug | shell |  | fixed: in shell mode the browser, mail, calculator and app keys start what Explorer's AppKey entries say; the volume OSD for the wheel is not added (left); untested in the app | [bug] |
| 1708 | bug | ops |  | fixed: same-path items restored in separate rounds so the clash names the item; cause inferred, untested in the app | Recycle Bin: Conflict dialog displays internal file names instead of original names when restoring duplicate files |
| 1712 | bug | shell |  | already fixed: e8414c72 marks the session start-up run (RunStuffHasBeenRun) so ShellAppRuntime no longer starts disabled entries | [Bug] Shell mode: startup entries disabled in Windows are still launched by a second pass (ShellAppRuntime.exe) |
| 1713 | bug | menu |  | fixed upstream already (see the issue 1713 note in ctxmenu.rs), issue just not closed | Edit with Notepad++ is blank |
| 1714 | bug | shell |  | left: too vague (Wallpaper Engine); its window is already hosted by wallhost.rs and the taskbar is hidden by design, needs details | BUG WALL PAPER ENGINE |
| 1715 | bug | preview |  | fixed: type icons are keyed by a generation that a registry watch on FileExts and Software\Classes bumps, so a new default program shows without restart; untested in the app | File icons are not automatically refreshed after changing the default application |
| 1719 | bug | net |  | fixed upstream already (see the issue 1719 note in folder_view.rs), issue just not closed | 右键菜单缺失和状态列缺失 |
| 1721 | bug | integ | #2373 | fixed: upstream PR #2373 | App Icon |
| 1723 | feature | view |  | built: Settings switch (off by default) makes Ctrl+Shift+letter open that drive; untested in the app | Shortcut for Drives |
| 1732 | bug | integ | #2612 | fixed upstream already (see the issue 1732 note in lib.rs), issue just not closed | [Bug] A second (non-elevated) launch while the elevated instance runs leaves an extra --background main and directlook.exe |
| 1735 | bug | view |  | left: by design so far: sizes remembered from an earlier run are shown and then measured again, since a folder's date does not change for edits deep inside it (foldersize.rs provisional); needs the reporter to say whether it also happens within one run | Rusty keeps recalculating folder sizes with no new files |
| 1745 | feature | preview |  | built: off-by-default setting asks the shell for thumbnails of online-only cloud files as Explorer does, skipping own readers/disk cache/decode for them; whether a third-party provider downloads the file is untested | OneDrive/Google Drive cloud-only thumbnails not displayed |
| 1760 | feature | preview |  | left: 4:4:4 H.264 needs chroma_format_idc 3 support in FilmCraft's or rustdecoder's H.264 decoder; too large for this round | H.264 in 4:4:4 cannot be played: no decoder takes it |
| 1766 | feature | meta |  | left: needs extraction straight to the paste target instead of a temp folder at copy time; not contained | Improvement Suggestions for Rusty Files |
| 1768 | bug | shell |  | fixed: the sign-in start (Task Scheduler task) starts itself again outside the task's job when the job allows it, so programs it starts are free of that job; likely cause from code, not confirmed; a job that forbids leaving is not worked around; untested in the app | [Bug] Applications launched through rustyfiles fail to spawn child processes using CREATE_BREAKAWAY_FROM_JOB |
| 1770 | bug | view |  | left: needs touch hardware (the report is through Android RDP); the list has no touch handling of its own and the cause (a touch drag taken as a pan) can't be checked here | Dragging a selection by touch doesn't work |
| 1775 | bug | menu |  | already fixed: WPS rows lost on Win10 by CMF_ASYNCVERBSTATE (since 1.1.5); 69820066 asks with it on Windows 11 only, untested in the app | 右键菜单wps的都不见了 |
| 1776 | feature | meta |  | built: setting for the mouse wheel to switch tabs (hover previews and menus not done), untested in the app | Feature Request: various ideas |
| 1780 | feature | view |  | left: a QTTabBar-style subfolder button on each folder with a cascading menu of its files and folders is a sizeable new UI piece; the address bar's arrows already list a folder's subfolders | 添加一个子菜单按钮 |
| 1782 | bug | shell |  | left: HyperGlass black over Remote Desktop; Desktop Duplication/WGC behaviour in an RDP session needs a Windows repro, no cause found from the code | Start menu and tray menu have glass effect only on the first click |
| 1785 | feature | dialog |  | fixed upstream already (commit 8ebd62a6), issue just not closed | 【优化】“Open File Dialog”默认的焦点设置为文件名/文件夹名编辑框 |
| 1788 | feature | view |  | fixed upstream already (see the issue 1788 note in entry.rs), issue just not closed | 【需求】支持文件列表过滤功能 |
| 1790 | feature | view |  | fixed upstream already (see the issue 1790 note in settings.rs), issue just not closed | 建议加上垂直标签功能 |
| 1793 | bug | menu |  | already fixed: ctxmenu.rs build_ex opens the top menu (WM_INITMENUPOPUP) and polls late-greyed rows (commits aa60ac63, ef42b91d, 69820066) | Notpad++ context menu item disabled |
| 1794 | bug | shell |  | left: native Start opens after resume from sleep; likely Windows taskbar-hide state on resume, needs a repro on Windows | 【bug】 呼出原生开始菜单异常 |
| 1800 | bug | net |  | fixed upstream already (see the issue 1800 note in workspace.rs), issue just not closed | FTP location cannot be kept in the sidebar (pin saved as ftp:\ and "network location" not listed) |
| 1803 | feature | shell |  | already fixed: the Dock page switch "Alt+Tab opens rustyfiles' window switcher" leaves Alt+Tab to Windows when off; a list-and-search switcher like FlipSwitcher is not built | [优化]能否不要接管系统的alt+tab切换最近应用的,不是很好用 |
| 1812 | feature | preview |  | built: off-by-default DirectLook setting lists a folder's items (up to 2000, folders first by name) under its card; untested in the app | DirectLook: could Space on a folder also list what's inside? |
| 1813 | bug | shell |  | cannot do: touchpad gestures are recognised by Explorer; with Explorer gone nothing turns them into actions, and rebuilding the precision-touchpad recogniser is far too large; the 1.1.6 switch turning itself off is not reproducible from the report | KEYPAD GESTURES |
| 1814 | bug | ops | #1854 | fixed: paste progress and questions shown in the window it was made in (from PR #1854); untested in the app | The paste prompt should be displayed on the operation window. |
| 1816 | design thread | dock | #1941 | left: PR #1941 is ~4000 lines (meters + clock card), too large for this round | Dock: CPU, memory and graphics card load beside Start, before I write much |
| 1823 | bug | dock |  | fixed: likely cause, a minimized window cloaked by its own program (browser session restore) was dropped like one on another desktop, untested in the app | Dock: after sleep/startup, a browser with 3 open windows shows only 2 in the Dock when rustyfiles starts |
| 1824 | bug | preview |  | left: bundle of five asks; camera thumbnails need an MTP/camera repro, second launches with /select already open as a tab in the running window unless "new window" is set, grid density/spacing/font size are separate features | Bug: Camera image thumbnails not showing & filename font size issues (plus window reuse and grid requests) |
| 1825 | feature | view |  | built: Settings > Tabs switch (off by default) goes to the tab already showing a folder instead of a new tab; untested in the app | Avoid duplicate tabs when opening a folder that is already open — switch to the existing one |
| 1833 | bug | integ |  | duplicate of #2128 | Is this from a trusted source? |
| 1837 | bug | dock |  | already fixed: desktop_live_wallpaper option, auto-on when Wallpaper Engine is seen (36a9884b) | Dock desktop layer covers Wallpaper Engine animated wallpapers |
| 1838 | feature | preview |  | built: DirectLook setting (off by default) to show PDF pages without the dark margin; untested in the app | DirectLook: turn off black border around PDFs? |
| 1841 | bug | ops |  | fixed: bin total cached while the bin folder is unchanged; cause is a guess from code, untested in the app | Intermittent slow file deletion with Fast Recycle Bin enabled |
| 1842 | bug | view |  | fixed upstream already (see the issue 1842 note in island.rs), issue just not closed | [Bug] Hover tooltips are clipped, and Date/Time widget misaligns on secondary monitor after opening on primary (Mixed DPI) |
| 1848 | feature | preview |  | left: DXF needs a vector drawing renderer and DWG is a closed format; no reader in the workspace and no new dependency allowed | DXF thumbnails |
| 1849 | bug | menu |  | already fixed: New+ (PowerToys sparse package) left the classic menu with CMF_ASYNCVERBSTATE in 1.1.6; pkgverbs now reads external-location manifests (issue 1514 fix), untested in the app | PowerToys BUG |
| 1857 | bug | preview |  | fixed upstream already (see the issue 1857 note in config.rs), issue just not closed | DirectLook settings unresponsive in Portable v1.1.6 - configuration path issue |
| 1858 | bug | ops |  | fixed upstream already (see the issue 1858 note in ops.rs), issue just not closed | New Folder is not working |
| 1862 | feature | view | #2685 | built: Settings switch (off by default) starts Column view at the opened folder, Windows + Mac (Mac from PR #2685, not built here); untested in the app | Column view: start from the opened folder instead of always showing two parent columns |
| 1864 | feature | dock |  | left: one centred bar of all three islands is a large layout feature | Dock: Unified Left+Middle+Right islands on center screen (same as KDE Plasma). |
| 1865 | feature | dock |  | already fixed: Dock search can be hidden (331e9f6d); tray-corner and Hydra icon asks too vague | The need of taskbar icons, Hydra icon state in dock and Research button removal |
| 1873 | feature | ops | #1909 | built: Public Desktop items the account may delete go the normal delete way (access check from PR #1909); untested in the app | [Enhancement] Desktop: let me delete Public Desktop items when Windows allows it, instead of refusing them all |
| 1874 | feature | shell |  | fixed upstream already (see the issue 1874 note in settings.rs), issue just not closed | Alt+Tab switcher always uses liquid glass, even with HyperGlass off and Windows transparency off, and has no setting to turn it off |
| 1880 | bug | menu |  | left: needs a Windows 10 repro; lead: on Win10 the Automatic material resolves to Blurred, which window_material turns into an opaque popup window | Non fully transparent corners in context menus |
| 1883 | bug | dialog |  | left: no dialog.log; if it says customized=true the #735 list covers it, otherwise Bandizip uses the legacy Win32 dialog API of #1149 | [Bug report] Bandizip 8.0 beta opens File Explorer dialog instead of RustyFiles dialog |
| 1884 | feature | net |  | already fixed: shared printers of a server are listed next to its folders (rf_win::network::shares, issue 2488) | soporte para rescursos SMB |
| 1887 | feature | ops |  | built: optional toolbar button runs the File Organizer on the open folder | Organizador de Arquivos como ferramenta |
| 1888 | feature | view |  | built: Sidebar icon size choice (16-32 px, default 16) for sections and folder tree; untested in the app | Change Icon Size in Side Bar |
| 1890 | bug | dialog |  | left: Chromium save dialog never appears; no cause found in the DLL or picker code, needs dialog.log and RF_DIALOG_TRACE=1 from a Windows repro | [Bug Report] "Save Image As" Option Not Opening Windows File Explorer/RustyFiles from Browser Context Menu |
| 1895 | not actionable | meta |  | cannot do: not a code problem | ITS DAMAGED MY SSD |
| 1902 | feature | view |  | built: optional Recent folders section in the sidebar (Off/5/10) from the folder history (frequent list not built; untested in the app) | Feture request |
| 1908 | bug | dialog |  | built: same change as #735 (add msedge.exe to the new list); untested in the app | Microsoft Edge file upload dialogs fall back to native Windows dialogs** |
| 1914 | feature | preview |  | left: makes DirectLook write files; the issue's own design questions (undo, encodings, files changed meanwhile) need the maintainer's answer first | DirectLook compare: copy a changed block to the other side (Meld-style) |
| 1915 | feature | preview | #1987 | built: Compare button over the preview pane for two selected files, plus an off-by-default setting to show the diff at once (from PR #1987); no shortcut yet, untested in the app | Preview pane: show the diff when two files are selected (off by default) |
| 1919 | bug | ops |  | fixed upstream already (see the issue 1919 note in sort.rs), issue just not closed | [Bug] Bulk Rename - Title Case |
| 1920 | bug | integ |  | left: coodesker conflict and caret offset have no repro detail | 跟coodesker冲突，无法正常显示 |
| 1923 | feature | menu |  | fixed upstream already (see the issue 1923 note in ctx_menu.rs), issue just not closed | git管理的目录能否将git操作显示为一级菜单 |
| 1928 | bug | menu |  | already fixed: Open in new tab is the small button left of Open (Shift+Enter); Settings switch "Similar commands as a button beside the row" (menu_side_buttons) off shows it as its own row | 新版没有在新标签页打开的选项了 |
| 1933 | feature | dock |  | left: reorderable left-island launchers and folder popups is a larger feature | movable icons on left dock + folders |
| 1936 | bug | view | #2105 | fixed: upstream PR #2105 | Dragging files onto the Recycle Bin in the sidebar does nothing (1.2.0, regression of #232) |
| 1938 | bug | dock |  | left: cause not found without the app names (tray-only pet window, ChatGPT pin kind) | Dock: a tray-only app gets a running-apps icon, and a pinned ChatGPT window shows as an unpinned app |
| 1939 | feature | dock | #2075 | left: PR #2075 (~500 lines) conflicts in 9 dock files on today's code, too large to redo now | Dock: option to merge the left island into the middle island |
| 1943 | feature | view |  | fixed upstream already (commit 80fda969), issue just not closed | Version datetime format |
| 1945 | bug | view |  | already fixed: 5f04e49e Properties shows the type name Windows gives an archive (properties_view.rs render_general) | Small issue of names for zip/rar/7z archives file type in properties menu |
| 1950 | bug | view |  | fixed: pinned tabs are restored with the Home/pages starts too (were kept only by Continue); a window opened at a folder by another program still opens that folder alone; untested in the app | 如何可以长期固定某一项标签 |
| 1954 | bug | shell | #1956 | fixed: upstream PR #1956 | Bug: Win+D restores the wrong window instead of showing the desktop |
| 1957 | feature | dock | #2111 | fixed: upstream PR #2111 | Hovering over window thumbnail preview in the dock doesn't preview the window full screen like in native windows |
| 1959 | bug | shell |  | duplicate of #1712 (disabled startup entries launched in shell mode; already fixed by e8414c72; the RAM figure has no detail beyond the screenshot) | Rustyfiles replacing Shell of windows opening every app in the startup (even the disabled) |
| 1960 | bug | shell |  | already fixed: 0f682160 sync_process leaves the dock to the guard when rustyfiles is the shell (after a9620d58) | Shell switch + "Start with Windows": --background still starts a plain dock at sign-in, the guard's host leaves with exit 0 and the shell falls back to Explorer (follow-up to #1150) |
| 1963 | bug | perf |  | cannot do: black frame during min/max animation comes from gpui's DirectComposition window, nothing in the app | transition issue |
| 1965 | feature | mac |  | left: macOS 26-only APIs in several files need availability fallbacks; too big to do unbuilt | [macOS] Support older macOS versions (e.g., macOS 15 Sequoia) |
| 1974 | feature | ops |  | left: far too large (new backup subsystem with scheduler, change triggers, filters and cloud destinations) | Feature request: Scheduled and change-triggered folder backups with cloud destinations |
| 1977 | bug | shell |  | fixed upstream already (commit 281bcee1), issue just not closed | Duplicate applications appear in RustyFiles' All apps list |
| 1986 | feature | shell |  | left: Stage Manager-style window groups are a new window-management subsystem, far too large for this batch | Add Stage Manager-style window groups on Windows |
| 1988 | bug | integ |  | left: Win+E hook drops seen in the log are already reinstalled; root cause needs a Windows repro | Windows Integration (Win+E) doesnt work |
| 1989 | feature | dock |  | left: grouping several apps under one icon is a large feature | middle dock docks |
| 1990 | question | meta |  | question, nothing to change | update |
| 1991 | bug | dock |  | left: pin file already guarded against loss (4f600cee in 1.2.0); cause not found, needs log | Dock icons on rusty disappeared |
| 1992 | bug | dock |  | left: vague reports from screenshots only | Taskbar bug |
| 1994 | bug | integ |  | duplicate of #2513 (windows hidden from remote capture by the glass engine) | remote control another PC， rustyfiles doesn't work |
| 1996 | feature | dock |  | left: Left and Top edges are supported nowhere in dock layout, a large feature | Dock position: add Left and Top, not only Bottom and Right |
| 1998 | bug | menu |  | fixed: with shell items inline the popup windows wait (max 500 ms) for the shell rows before opening, so no short-then-grow flicker, untested in the app | Context menu flickers and grows when shell extensions load in, instead of opening at its final size |
| 2000 | feature | dock |  | cannot do: Windows' emoji font has no flag glyphs and the repo ships no flag images | Dock input language: option to show a country flag instead of RUS / ENG text |
| 2007 | feature | menu |  | fixed upstream already (see the issue 2007 note in ctx_menu.rs), issue just not closed | Allow disabling built-in image actions in the new context menu |
| 2017 | bug | dialog |  | left: Reqable gets a path but says it can't open it; the DLL returns a file-system item for the pick, no cause found from code; needs RF_DIALOG_TRACE=1 log | [Bug] Reqable HAR export fails with "Failed to open save location!" when using rustyfiles Save dialog (v1.2.0) |
| 2027 | bug | view | #2402 | fixed: upstream PR #2402 | Pin to sidebar holds the UI thread (19.8 s, then for good): every folder stays on Loading |
| 2031 | bug | perf |  | left: font preview is Windows' own preview handler; no cause found without measurements | incredibly laggy font preview in sidebar |
| 2033 | bug | integ | #2043 | fixed: upstream PR #2043 | Win+E (or any launch) reuses a rustyfiles window on another virtual desktop and switches Windows to that desktop |
| 2034 | feature | view |  | built: selection menu gains same first letter, files only, folders only (Compress question needs no change) | About Selections Options and others |
| 2048 | bug | shell |  | left: by design; Alt+Tab stands down while a full-screen program is in front and Explorer runs, so Windows' own switcher takes the game out of full screen (rf-win winkey shared.rs, docs/design/shell-keys.md) | The custom Alt+Tab UI doesn’t work when a fullscreen app is active  Description |
| 2049 | feature | dock |  | cannot do: battery widgets embed into Explorer's taskbar, the Dock cannot host them | Add support for taskbar battery indicators in the custom dock |
| 2051 | bug | shell |  | fixed upstream already (see the issue 2051 note in ops.rs), issue just not closed | [Bug Report / Feature Request] Pin/Unpin operations not working for .lnk shortcuts and missing "Pin to taskbar" |
| 2052 | feature | view |  | already fixed: the tab strip shrinks tabs and then scrolls (overflow_x_scroll, the wheel scrolls it; since 47bb3650); tabs can also stand in a column at the left (issue 1790). A tab bar inside the right pane was not built | Pestañas scrolleables |
| 2053 | bug | integ |  | duplicate of #2513 (hidden from capture); the bottom-edge taskbar flash was not looked into | bug |
| 2055 | bug | dock |  | left: freeze with no log, cause not found from code reading | Right dock freezing when interacting with any botton on then. |
| 2056 | bug | menu |  | fixed upstream already (commit 0b103eef), issue just not closed | Set "open in terminal" to: Rex's path issue. |
| 2060 | feature | integ |  | left: MCP server is a new subsystem and would need a new dependency | Proposal: optional MCP server so AI assistants can work with the open window |
| 2065 | bug | shell |  | already fixed: e8414c72 (after 1.2.2) marks the Run keys as run, so Windows no longer starts the startup apps switched off in rustyfiles' list | Disabled startup apps |
| 2066 | feature | search |  | built: Ctrl+Shift+Enter in HyperSearch starts the app/program as administrator (hint shown), untested in the app | Hypersearch seçeneğinde yönetici olarak çalıştır |
| 2068 | feature | shell |  | already fixed: centred Start button exists (dock_left_centre, issue 971) and Start opening after Win+V is fixed by f42c8c1b (after 1.2.2); widgets on the dock are a separate feature not built | 建议提交: |
| 2071 | bug | shell |  | cannot do: a normal-integrity keyboard hook gets no keys while an elevated window is in front (UIPI); it needs a signed uiAccess build, listed as a known limit in docs/design/shell-keys.md | Native Windows Start and Alt+Tab appear when an elevated application has focus |
| 2081 | bug | view |  | fixed: rename box after Windows' own New item in the classic menu (first request, hidden commands inside Windows' classic menu, not done; untested in the app) | Classic Windows menu: honor hidden/display settings and support inline rename after creating new items |
| 2085 | feature | ops | #1937 | built: Outlook messages handed over as storages saved as .msg (from PR #1937, New Outlook async drop not taken); untested in the app | Unable to copy emails from Outlook. |
| 2092 | bug | shell |  | left: only screenshots and "picture or slideshow does nothing" on 1.2.0, no log; wallpaper code changed since (live wallpaper 9fd77487); needs a repro on today's build | 无法更换桌面壁纸 |
| 2095 | bug | shell |  | left: the RefCell-already-borrowed panic needs a stack trace to find its caller; the "window not found" lines come from the gpui-pre-windows fork, which cannot be changed here | Shell / Dock: errors in the log (RefCell already borrowed, window not found, desktop toolbar not registered, dock window not answering) |
| 2097 | feature | dock | #2473 | fixed: upstream PR #2473 | No windows build vpn in the right tray, also no icon that says connnected to vpn |
| 2098 | bug | integ | #2254 | fixed: upstream PR #2254 | Microsoft Photos Previous/Next Navigation Reversed with Descending Sort Order |
| 2106 | bug | view |  | already fixed: b8138a9b (issue 1950) restores the last session's pinned tabs on every start; untested in the app | 固定标签页丢失 |
| 2115 | bug | menu |  | fixed upstream already (see the issue 2115 note in sta.rs), issue just not closed | "Open with" on a video file stays on Loading… (sometimes for about a minute, usually ~1 s) |
| 2116 | bug | preview |  | fixed upstream already (see the issue 2116 note in video_thumb_helper.rs), issue just not closed | Video thumbnails: the helper times out on 1080p x265 MKVs and turns itself off |
| 2118 | bug | dock |  | fixed: the adaptive tone is looked at every 100 ms instead of 250 ms, so the wrong colour lasts about half as long; untested in the app | Dock bar wrong color for ~0.5 s |
| 2120 | bug | shell |  | left: Win+V is passed to Windows in shell mode (a946bc62) and the empty box is Windows' own clipboard panel; needs a repro on today's build with and without Explorer | Windows Clipboard History is not working ( Windows Key + V) |
| 2124 | feature | perf |  | left: issue 2513 switch keeps windows visible with a plain backdrop; glass both shown and captured needs 24H2 capture exclusion | HyperGlass that stays visible in screen sharing where Windows has no capture exclusion (Windows 10, Windows 11 before 24H2) |
| 2128 | bug | integ |  | built: off-by-default switch opens downloaded/Internet-zone files alone, others keep the folder walk, untested in the app | "Is this file from a trusted source?" prompt in Photos when opening pictures with folder navigation (open_packaged_alone = false) |
| 2135 | bug | shell | #2281 | fixed: upstream PR #2281 | Alt+Tab switcher: bringing the chosen window forward waits on the UI thread (up to ~550 ms) |
| 2137 | bug | integ |  | left: AUMID is already set early and matches Velopack shortcuts; cause of the second taskbar icon not found | Windows: Duplicate taskbar icon when launching RustyFiles from a pinned shortcut |
| 2141 | bug | shell |  | left: likely by design; the Files row in Start's search results starts rustyfiles in the background to search files (start.rs start_main); needs the user to confirm which button | 点开始菜单的按钮无法获取焦点并关闭开始菜单 |
| 2142 | feature | ops |  | built: first version, drive properties open Windows' Optimize Drives; per-file fragment counts left | [Feature Request] Fragmentation report and defragment/optimize action for drives |
| 2143 | feature | view | #2160 | fixed: upstream PR #2160 | [Feature Request] Reset settings to default, per section and all at once |
| 2146 | feature | dock |  | built: off-by-default Start button command (e.g. Open-Shell StartMenu.exe -toggle), untested in the app | Dock: option to open a third-party Start menu (e.g. Open-Shell) from the Start button |
| 2147 | bug | shell |  | fixed: the Start panel stays unseen while its glass starts (at most 250 ms) and eases in on the glass, the plain fill only when the glass fails or is late; untested in the app | Start panel flickers: solid plain fill shows before the glass renders |
| 2148 | feature | integ |  | left: per-monitor dock with its own windows exists; app icons are the windows' own, icon customization too large | Icon Customization and Icon not using default |
| 2149 | bug | net |  | fixed: a refused FTP sign-in opens user name and password dialogs, kept for the session only; untested against a real server | Unable to visit protected ftp servers |
| 2150 | feature | dock |  | left: general complaints, no concrete bug | Dock Behaviour |
| 2154 | bug | dock |  | left: icons missing after sign-in; task feed and icon retries look sound in code, needs a log from a Windows start | Iconos en la barra de tareas no suelen aparecer correctamente |
| 2155 | bug | integ |  | fixed: Win+E switches to a restored tab of the same place instead of adding a second one, untested in the app | Win+E Shortcut |
| 2163 | feature | dock |  | fixed: strip under the middle island's glass down to the screen edge takes the pointer and clicks the item above, untested in the app | Dock: make the whole strip down to the screen edge clickable (hit area of the items) |
| 2168 | feature | view |  | left: the reporter is building theme previews themselves and asked the owner whether they belong in the opened card or a page of their own; a design question for the owner, no PR yet | Show a preview of every theme under Theme folder |
| 2171 | bug | preview |  | left: colour management needs the display's profile and a transform in every decode path plus the renderer; too large for this round | Pictures are shown without color management (oversaturated on wide-gamut displays) |
| 2184 | bug | dock |  | fixed upstream already (see the issue 2184 note in linkicon.rs), issue just not closed | Icon on dock is different from the file icon |
| 2186 | feature | view |  | fixed upstream already (see the issue 2186 note in settings_view.rs), issue just not closed | 【优化】设置窗口中的搜索结果没有包含“键盘和鼠标”页面的快捷键设置项 |
| 2187 | bug | view |  | fixed upstream already (see the issue 2187 note in tags.rs), issue just not closed | tags delete |
| 2189 | bug | preview | #2242 | fixed: UAC shield drawn on programs and shortcuts that ask for admin rights (from PR #2242), untested in the app | UAC shield indicator not showing on icons. |
| 2190 | bug | ops | #2275 | fixed upstream already (see the issue 2190 note in fastcopy.rs), issue just not closed | Copy/move: two files with the same name, "Replace" twice, one file is lost |
| 2191 | bug | dock |  | fixed: upstream PR #2236 | Dock: with the taskbar shown, a second monitor keeps no room for the Dock |
| 2192 | bug | dock |  | fixed upstream already (see the issue 2192 note in host.rs), issue just not closed | Dock on the right edge: the Start island is far too long, the clock overflows its island |
| 2193 | bug | preview |  | fixed upstream already (see the issue 2193 note in thumb_limit.rs), issue just not closed | A thumbnail provider that never answers stops all thumbnails and shortcut icons |
| 2194 | bug | integ |  | fixed upstream already (see the issue 2194 note in default_fm.rs), issue just not closed | Removing the archive / default app registration leaves registry values behind |
| 2195 | bug | dock |  | fixed: upstream PR #2233 | Dock tray host: Explorer's taskbar stalls while rustyfiles runs |
| 2196 | feature | view |  | built: upstream 5bd9abda (PR #2789) merged in and replaces our switch; Down/Up fill the address box | very menial down button feature |
| 2198 | feature | preview | #2238 | built: sync badge and Status column show syncing, pending, error and excluded states (from PR #2238), untested in the app | Add syncing status icon/badge for files and folders |
| 2203 | bug | view |  | fixed: upstream PR #2216 | Links/Redirects in settings not working |
| 2205 | feature | preview | #2414 | built: Edit button in the preview pane for Markdown and plain text behind an off-by-default setting (from PR #2414; DirectLook editor was already in); untested in the app | Feature request: edit Markdown and text files directly in the preview pane (optional, toggle in Settings) |
| 2208 | feature | view | #2268 | already fixed: 518fcdbb, Layout panel switch "Hide extensions in this folder" kept per folder in layouts.json | Option to hide file extensions per folder |
| 2210 | bug | net |  | fixed upstream already (see the issue 2210 note in shellfolder.rs), issue just not closed | 不支持第三方软件 设备 |
| 2234 | feature | dock |  | built: "Dock size on the other monitors" choice (default same as main dock), untested in the app | Custom Dock size for portrait second monitor |
| 2240 | bug | meta |  | already fixed: vendored Velopack sends a User-Agent and reports the reason (d7910d70) | bug: check for update button doesn't work |
| 2247 | feature | shell | #2262 | built: Settings > Dock switch (off by default) puts HyperTask on Ctrl+Shift+Esc via the IFEO Debugger value written by an elevated copy, from PR #2262; untested in the app | Ctrl+Shift+Esc can open HyperTask instead of Windows' Task Manager |
| 2260 | bug | dock |  | duplicate of #2678 | incorrect icon in the taskbar |
| 2271 | feature | view |  | left: the grouped List is built row by row per group, and filling columns inside each group needs a new layout of the grouped list (rows per group column, sideways scrolling across groups); too large for this batch | Support "Fill the List column by column" when Grouping is enabled in List view |
| 2278 | bug | shell |  | left: apps started by the user's own PowerShell script or Run entries choose their own window; the cause is not shown by the report and needs a repro under the shell | Experimental Windows shell: startup apps open in foreground instead of background |
| 2284 | feature | menu |  | built: first version: Git submenu in a repo has Stage/Unstage (selection), Commit…, Pull, Push, Fetch; diff/log/stash/branches left (branch button exists in status bar), untested in the app | [Feature Request] Expand the Git context menu to support essential Git operations |
| 2287 | bug | search | #2299 | fixed: upstream PR #2299 | HyperSearch Number of Entries |
| 2288 | not actionable | meta |  | cannot do: not a code problem | xmrig miner |
| 2289 | bug | perf |  | left: 1 s delay cause not found; showing the window after its first frame is too risky untested | Win+E: an empty black window flashes before the real window, and the window takes about a second to show |
| 2294 | bug | net |  | fixed upstream already (see the issue 2294 note in folder_view.rs), issue just not closed | Network drives and locations |
| 2295 | feature | search | #2326 | fixed: upstream PR #2326 | Advise: Add a small rustyfiles icon to the HyperSearch interface. |
| 2296 | feature | view |  | left: the Recycle Bin is its own view with a details list only; Grid and Photos need a second layout of that view with thumbnails of the deleted files and its own selection, drag and menus; too large for this batch | Recycle Bin Doesn't Have Grid & Photos Layouts |
| 2303 | bug | integ |  | left: Fonts already opens through Explorer (#2273); no cause found for the Ditto/CopyQ conflict | 关于剪贴板相关的软件的冲突问题 |
| 2306 | bug | dock |  | fixed upstream already (see the issue 2306 note in seasonal.rs), issue just not closed | dock not working after 1.2.1 |
| 2312 | feature | view | #2711 | built: switch (off by default) in Settings > Appearance > Sidebar puts the sidebar at the right edge; full RTL layout not done (needs GPUI); untested in the app | Feature Request: Option to move the sidebar to the right (and RTL layout support) |
| 2318 | bug | dock |  | fixed: minimized windows fly to their dock icon while the taskbar is hidden, untested in the app | minimizing works wrong |
| 2324 | feature | view |  | built: theme.toml [extension_colors] (single extensions or named groups, "folder" for folders) colours the file names in every view; no icon tint, Windows only; untested in the app | Feature request: per-extension file coloring (color-code files by extension) |
| 2329 | question | dock |  | question, nothing to change | dock |
| 2330 | bug | view |  | left: Manage Access is OneDrive's own window started by its shell verb; no cause found in the invoke code (owner window and point are passed as for other verbs), needs a Windows repro with OneDrive | Cannot display Manage Access dialog completely |
| 2333 | feature | menu |  | left: the issue only says Windows 26H2 lets users customize the context menu; I found no documented API for that to hook into and the screenshot doesn't name one | context menu |
| 2334 | feature | view |  | built: first step, Settings > Files "Vim keys" (off by default): j/k, h/-, l, gg/G and / in the file list; no Ctrl+U/D, yy/dd/p, gt/gT or mode indicator yet; untested in the app | Feature request: optional Vim-style keyboard navigation mode |
| 2336 | bug | shell |  | fixed: rf-glass drops a window destroyed before its capture exclusion quietly instead of a falls-back warning; the unlabelled "Invalid window handle" line comes from the gpui-pre-windows fork (DirectManipulation teardown), not changed here | Log: "Invalid window handle (0x80070578)" each time a short-lived window closes |
| 2340 | bug | shell |  | left: needs a repro; with "Use Windows' own desktop" Explorer's taskbar is still there under ours, quick clicks may reach it, nothing in the code shows the path | Native Windows menu appears after several quick right-clicks on the taskbar |
| 2341 | bug | shell |  | left: likely the hook standing down on a late heartbeat (fail-open by design) or a full-screen window; cannot tell which without a log, needs a repro | Windows Alt+Tab sometimes wins over rustyfiles (possible race condition) |
| 2342 | bug | dock |  | duplicate of #2318 | UI BUG ISSUE AFTER MINIMIZING AN APP |
| 2343 | bug | mac | #2688 | fixed upstream already (see the issue 2343 note in ItemDisplay.swift), issue just not closed | macOS Home Folder (or other Finder - Customize Folder) Icons |
| 2344 | bug | mac |  | fixed upstream already (see the issue 2344 note in Columns.swift), issue just not closed | [mac] Folder Alias (Shortcut) Opens Finder |
| 2346 | bug | i18n |  | built: first part; menus, message boxes and the Recycle Bin list now carry roles and names for screen readers; dropdowns, Settings pages, Properties, Status Center and the shell parts not done; untested with NVDA | Program has non readable parts for screen readers |
| 2349 | bug | shell |  | fixed upstream already (see the issue 2349 note in notice.rs), issue just not closed | Snip: the notice after a screenshot has glass although the Dock's "Solid background" is on |
| 2364 | bug | ops |  | left: cause not found from code; Alt is still read at the drop (#862 code in place); needs a Windows repro | Alt+drag doesn't create a shortcut (regression of #862) in 1.2.1 |
| 2365 | bug | archive |  | fixed upstream already (see the issue 2365 note in dnd.rs), issue just not closed | Can't drag files out of an archive (ZIP etc.): the drag doesn't start |
| 2367 | bug | view |  | fixed: in the Explorer look the sidebar's Home row asks Windows 11 for its own Home icon instead of the flat glyph; untested in the app | Explorer View Home Icon |
| 2368 | bug | dialog |  | left: same symptom as #1890 (Chrome folder picker for the download location); no cause found from code | Issue With google chrome |
| 2370 | bug | dock |  | fixed: hidden dock stays down at the edge over full-screen games (shell's busy/D3D state), untested in the app | Dock still opens at the bottom screen edge during fullscreen games |
| 2371 | bug | integ |  | fixed upstream already (commit e5755987), issue just not closed | [Bug] "Add link" button in HyperDownload 0.2.1 window does nothing (connection to 127.0.0.1:8057 fails) |
| 2372 | feature | meta |  | duplicate of #2709 (the same search-while-typing switch was built there; this batch's copy was dropped) | Some minor suggestions for improvements |
| 2377 | bug | perf |  | left: no cause found in the code without profiling | High CPU/GPU usage during fast scrolling and drag-selection on Windows |
| 2383 | bug | meta | #2415 | cannot do: hang is in Velopack's Setup.exe; PR #2415 changes vendor/ and the release workflow | Fresh install: Setup.exe hangs forever at "Starting process install hook" (Velopack splash frozen) |
| 2385 | bug | perf |  | fixed upstream already (see the issue 2385 note in capture.rs), issue just not closed | Glass Dock keeps DWM busy on a hybrid-GPU laptop with an external monitor; cursor stutters |
| 2386 | bug | integ | #2373 | fixed: upstream PR #2373 | Running window and taskbar button ignore the chosen App icon |
| 2409 | bug | view |  | fixed upstream already (commit a8a4b287), issue just not closed | File/Folder properties "Size on disk" incorrectly displayed for compressed NTFS folders |
| 2410 | bug | net |  | left: no cause found in the drop path for UNC folders (paths, transfer and drop checks treat \\server\share like a drive); the report leaves what happens blank, needs a log or repro | Drag and drop doesn't work in folders opened by UNC path (\\server\share), works on the same share mapped as a drive letter |
| 2418 | feature | dock |  | built: touch keyboard button in the control centre on touch screens, untested in the app | Need Keyboard tile/card in docker along with wifi/control panel |
| 2419 | bug | perf |  | left: no cause found in the code without profiling | Slowness when moving the mouse between files on an Arm-based system |
| 2422 | not actionable | meta |  | cannot do: not a code problem | my anti virus tell me it is virus |
| 2424 | feature | meta | #2676 | fixed: upstream PR #2676 | Shortcuts compatibility and others |
| 2427 | bug | search | #2435 | fixed: upstream PR #2435 | 50000 files search  in network share  limit hardcoded in code |
| 2428 | feature | ops |  | built: New menu and palette make several folders, one name a line; several files not done; untested in the app | "Create multiple folders/txt files/anything from new" feature |
| 2430 | bug | dock |  | left: Snap Assist thumbnails missing with the Dock; cause not found in code, needs a Windows repro | Snap Assist thumbnails don't appear when Dock is enabled |
| 2431 | bug | dock |  | fixed upstream already (commit 3fc83aae), issue just not closed | Icon Magnification Off toggle not working |
| 2432 | bug | shell |  | duplicate of #2564 | the windows snips tools shows windows own notification instead of rustyfiles notification center |
| 2439 | bug | dialog |  | fixed upstream already (commit da7c8116), issue just not closed | "Open file" dialogue uses default dialogue setting improperly |
| 2440 | bug | perf |  | already fixed: Settings > Integration > Stay visible to screen sharing and remote desktop (issue 2513) | Nvidia Shadows not working when using Hyper Glass |
| 2446 | bug | view |  | fixed upstream already (commit a152b9e5), issue just not closed | Address bar: %HOMEPATH% fails because it has no drive letter |
| 2464 | bug | dialog |  | left: too little detail (no app, no log); likely the same as #1890 | File explorer not working |
| 2469 | bug | shell |  | left: Wallpaper Engine decides where its input goes by the window under the pointer; "Use Windows' own desktop" already exists for it; needs a repro with today's live wallpaper support (9fd77487) | wallpaper engine interactions don't work |
| 2480 | feature | perf |  | left: restore animation is off on purpose in shell mode (issue 2086); Windows has none for raising a non-minimized window | Alt + Tab Animation |
| 2481 | feature | i18n |  | built: experimental switch (off by default) under Settings > General adds Arabic, Hebrew and Persian to the language list, still drawn left to right; untested in the app | Offer the existing Arabic translation in the language list (experimental / opt-in) |
| 2482 | bug | shell |  | left: the report is one screenshot of an error on "open location" in a process list, with no text; cannot tell which list or which error | 进程里打开位置提示错误 |
| 2483 | feature | dock |  | built: icons can be reordered inside the hidden-icons panel with an insertion line, untested in the app | Feature request: allow reordering tray icons inside the overflow panel |
| 2488 | feature | net |  | fixed upstream already (see the issue 2488 note in network.rs), issue just not closed | [Bug] Shared printers are not visible when browsing \\ip\ or \\server\ in rustyfiles |
| 2489 | bug | view |  | fixed: the pointer hid on every key that ran an action (GPUI default); now only while typing and only with Windows' Hide pointer while typing on; untested in the app | 严重bug 光标不见了 |
| 2491 | bug | view | #2674 | fixed: macOS header dividers resize the two adjacent columns together (upstream PR #2674 applied as is); not built here (Swift, macOS only), untested in the app | Columns acts weird |
| 2494 | bug | preview |  | fixed upstream already (commit cce82094), issue just not closed | Intermittent image preview failure: previews are replaced by file icons |
| 2496 | bug | view |  | fixed upstream already (commit 75ea89a0), issue just not closed | Manually pinned folders in sidebar still show generic folder icon instead of desktop.ini icon (v1.2.2 regression of #1771) |
| 2497 | feature | view |  | already fixed: d6324aa1 (issue 2553) makes a right-click on the blank part of the Name column open the folder background menu; a dragged Name width is kept and leaves the space right of the columns empty (issue 239) | 文件列表第一列的默认宽度太宽了 |
| 2498 | bug | ops |  | fixed: an interrupted copy or move is offered for resuming only once (journal claimed); untested in the app | 文件夹移动中断会一直继续的弹窗，复制移到文件夹也报错路径找不到 |
| 2500 | question | meta |  | question, nothing to change | How to hide tray icon ? |
| 2503 | feature | view |  | built: Settings > Appearance > "Thinner text" (off by default) draws the UI text at weight 350; the report's picture was not readable, so the cause on that PC is unconfirmed; untested in the app | 字体过粗 |
| 2506 | bug | view |  | left: the video is not readable here and the text does not say where the icons overlap (desktop, sidebar or dock); no overlap found in the sidebar's layout code | A little UI bug in the "network" icon trapped by the trash shortcut |
| 2508 | bug | dock |  | fixed upstream already (commit 3876f3d0), issue just not closed | "Always One Bar" Dock Style doesn't work when the "Hide the dock automatically" option is enabled |
| 2513 | bug | integ |  | built: off-by-default switch keeps windows visible to screen sharing and remote desktop (glass falls back), untested in the app | Rustyfiles Gui doesn't be captured properly in my remote desktop |
| 2514 | feature | meta |  | cannot do: needs the maintainer to publish releases on a mirror | 加一个cnb更新吧 |
| 2516 | bug | perf |  | left: no cause found in the code without profiling | 在内网环境，深信服VDI云桌面下使用，CPU占用过高，导致卡顿 |
| 2517 | feature | dock |  | built: "Large badges on the icons" switch (macOS-style attention badge, app badge top-right), untested in the app | Make Dock app-icon notifications more visible, like macOS badges |
| 2518 | bug | shell |  | already fixed: the flood of startup apps is stopped by e8414c72; a BSOD or the BIOS not seeing drives cannot come from a user-mode shell, and the guard already falls back to Explorer after crashes | Experimental Shell Windows Explorer Replace Boot Loop |
| 2520 | bug | net |  | fixed: Explorer FTP network locations (ID-list targets) now listed under Network and open as ftp://; untested in the app | FTP 网络位置无法正常工作 |
| 2521 | bug | dock |  | already fixed: "keep windows visible to screen capture" switch (issue 2513, Settings > Integration) | The Dock doesn't render in Screenshot, Screenshare or Remote Desktop. |
| 2522 | bug | dock |  | fixed upstream already (see the issue 2522 note in model.rs), issue just not closed | OneNote displays Sticky notes logo in dock instead of the pink one like in Windows native taskbar |
| 2523 | bug | dialog |  | left: REAPER crash with no crash log; REAPER's save window is likely the legacy hooked Win32 dialog, nothing to change found | REAPER Bug |
| 2525 | feature | dock |  | left: too vague; no behaviour named for the ice, and seasonal decorations can be turned off | Ice above the tasknar |
| 2526 | feature | mac |  | cannot do: a Finder Sync extension of another app cannot be hosted here; needs an API from TurtleGit | macOS: support TurtleGit file-status overlays and context menus |
| 2527 | bug | menu |  | left: needs a Windows 10 repro; no cause found in the code for the menu opening centred | Right-click menu glitched on Win10 |
| 2529 | feature | archive |  | built: thumbnails of pictures inside archives behind a switch (off by default); left: the archive password manager; untested in the app | 关于打开压缩包的建议 |
| 2531 | bug | preview |  | cannot do: "strange folder icons" has one screenshot and no steps; needs a Windows repro | Strange Folder Icons |
| 2535 | bug | preview |  | fixed: upstream PR #2786 (overlay window controls stay white), merged in | 预览视频右侧标题栏显示有bug |
| 2536 | bug | ops |  | fixed upstream already (see the issue 2536 note in ops.rs), issue just not closed | 复制替换同名文件时有bug，进度条不走 |
| 2542 | feature | preview |  | built: off-by-default setting draws pictures smaller than their tile at their own size, centred; untested in the app | 图片缩略图显示 |
| 2543 | feature | view |  | already fixed: a dragged Name column width is saved and rows end at their columns so the space after Size is empty background (issue 239); right-click blank space beside a name opens the background menu (d6324aa1, issue 2553) | 文件管理器中列表方式建议 |
| 2544 | feature | view |  | already fixed: e4cde92e (issue 2081) opens the rename box after Windows' own New > Folder in the classic menu; rustyfiles' own New folder already opened it (ops.rs create_new_here); untested in the app | [Feature request] Start renaming a newly created folder immediately, like File Explorer |
| 2545 | bug | dock |  | cannot do: Discord/Mullvad network drop; no network code in the dock and cannot reproduce | rust based discord |
| 2549 | feature | view |  | built: a tag's sidebar row gets a right-click menu with "Add to bookmarks bar"; the bookmark opens the tag by id (new tab on Ctrl/middle click) in the tag's colour; no drag-to-bar, label does not follow renames; untested in the app | [Feature Request] Allow adding tags to the bookmarks bar |
| 2563 | bug | dialog |  | built: covered by the #735 list (InDesign's Relink dialog adds its own check box); untested in the app | Adobe indesign açılan pencereler |
| 2564 | bug | shell |  | left: Windows' own toast banners are drawn by Windows; Do not disturb in the notifications panel silences them; showing other apps' notifications in HyperIsland is a new feature | New hyperisland displays under windows own notifications |
| 2566 | bug | perf |  | left: no cause found in the code without profiling | 会发生和原生的文件浏览器都卡死的情况。 |
| 2567 | bug | dialog |  | fixed: names ending in a dotted date or number now get the type's extension added; cause inferred from code, untested in the app | outlook保存附件excel表格，概率丢失xlsx后缀名。 |
| 2573 | bug | integ |  | left: no detail on dialog vs drag for the Claude upload, needs dialog.log | upload to claude or other ai apps not working |
| 2575 | bug | dock |  | left: 3 px light strip on the layered backdrop; band or theme tone could cause it, needs a Windows repro | Dock: white/light 3 px strip along the top edge of the dock backdrop (all monitors) |
| 2579 | bug | integ |  | left: mouse disconnects with no log; rustyfiles has no low-level mouse hook | mouse bug |
| 2580 | bug | dock |  | fixed: upstream 127fd0db (PR #2778, 200 ms transition), merged in | Dock height jumps when switching from a maximized window back to floating islands |
| 2581 | bug | shell |  | left: brightness and volume OSD is HyperIsland (off by default, in 1.2.2); an All apps category view is a new feature with no category data in the app list | [Shell / v1.2.2] Brightness and volume OSD overlays missing + Start menu missing All Apps category view |
| 2583 | bug | shell |  | left: the report says only "alt+f4 is not working" with no place; on the desktop Alt+F4 closes nothing on purpose (desktop cover.rs); needs where it fails | important |
| 2586 | bug | mac | #2671 | fixed: Mac selected tile shows its whole name (PR #2671), untested, not built | [mac] Show Full File Name on Selection |
| 2587 | bug | net |  | fixed upstream already (commit 57438c1d), issue just not closed | \\remotePC\c$ access denied |
| 2589 | feature | dock |  | already fixed: right island publishes RustyFiles.Dock.* overlay host properties (glass, slot, request width) | Expose a stable integration point for third-party dock overlays |
| 2591 | bug | integ | #2612 | fixed: launch from a normal app opens a one-shot window beside the elevated copy (idea of PR #2612), untested in the app | Opening folders from normal apps (e.g. Steam) fails with 'already running as administrator' dialog instead of opening a tab |
| 2595 | bug | shell |  | duplicate of #2048 | Bro The Alt Tab Is Bugging Between Windows And Rustyfiles |
| 2609 | bug | dock |  | already fixed: "keep windows visible to screen capture" switch (issue 2513); the dock's glass is the same whatever the window backdrop | Dock and taskbar are both missing in a RustDesk session (Windows 11 26200, Mica backdrop) |
| 2618 | feature | dock |  | left: media controls in the hover preview need a new row and window sizing; too large for this round | The Controls Of Spotify When Hovered On It Is Not Showing. |
| 2619 | not actionable | meta |  | cannot do: not a code problem | Toggling "Start with Windows" triggers Kaspersky (PDM:Trojan.Win32.Generic) and deletes app files on v1.2.2 |
| 2622 | feature | integ |  | built: first part, hwnd per window in --state and distinct exit codes; in-place navigation and window targeting left | [Feature Request] Complete CLI / IPC API for third-party launchers (window HWND, in-place navigation, status codes, docs) |
| 2625 | bug | preview |  | left: no code path keeps the file open after rustyfiles ends (Rust opens share read/write/delete, the player is in-process); cause not found without a repro | Playing a mp4 video with rustyfiles, makes VLC not be able to play it, even if you end the task for rustyfiles |
| 2629 | feature | view |  | built: switch (off by default) frames the active pane of dual pane in the accent colour with a faint glow; untested in the app | Double view |
| 2636 | bug | dock |  | fixed: apps started from the dock may take the foreground (AllowSetForegroundWindow), untested in the app | Third-party application windows briefly appear and then disappear when launched from the Dock |
| 2637 | bug | dock |  | duplicate of #2636 | Third-party application windows briefly appear and then disappear when launched from the Dock |
| 2641 | bug | perf |  | left: no cause found in the code without profiling | Background Significant GPU usage |
| 2643 | bug | meta |  | left: support question without details; uninstall already undoes the registrations | Unable to uninstall rustyfiles |
| 2646 | bug | dialog |  | left: same symptom as #1890 (Brave download location prompt never appears); no cause found from code | In browser: "confirm download location" window from RustyFiles fails to appear, cannot download anything unless the option to confirm download location is disabled |
| 2648 | bug | view |  | left: no wait found in the click path (sidebar rows navigate on release, single-click opens on release); the reporter's logs were still to come, needs a trace | Click Latency for Pinned/Single Click folders |
| 2652 | bug | shell |  | left: the report has no text beyond the title; needs steps and a log | Switching between windows using ALT + TAB is not working |
| 2656 | bug | dock |  | left: "dock doesn't show up" with no details or log | dock doesn't show up |
| 2663 | bug | dock |  | duplicate of #2678 | Brwoser/App Logo bug in alternative taskbar design |
| 2667 | feature | dock |  | already fixed: seasonal decorations can be turned off (Settings > General) | New dock design in winter mode is not visually appealing |
| 2670 | bug | view |  | fixed upstream already (see the issue 2670 note in folder_view.rs), issue just not closed | Column view: a drop on another column does nothing, and an item in a non-current column cannot be dragged out |
| 2673 | bug | ops |  | left: cause of the stuck move notice not found from code; the new #1524 switch shows such questions in a window | Reporting a bug related to file transfer , moving files in folder . |
| 2675 | bug | dock | #2676 | fixed: upstream PR #2676 | Dock and desktop icons disappear while switching virtual desktops |
| 2678 | bug | dock |  | fixed: two pins of one program keep their own icons in the icon cache, untested in the app | Browser app icon used instead of browser icon when both exist on the Dock |
| 2681 | bug | shell |  | left: media keys go through the shell hook part since faff1caf (2761); no log, so the cause cannot be told; needs a repro on today's build | keyboard media controls not working |
| 2692 | bug | preview |  | fixed upstream already (see the issue 2692 note in thumbs.rs), issue just not closed | Icon not correct |
| 2706 | bug | perf |  | left: no cause found in the code without profiling | rustyfiles keeps DWM about ten times busier while idle, with or without glass |
| 2708 | feature | i18n | #2711 | left: the right-to-left layout needs changes inside GPUI (PR #2711 vendors a patched GPUI under vendor/, outside what may change here); Hebrew can now be picked through the experimental switch of #2481, still drawn left to right | Hebrew interface: offer the finished translation with a right-to-left layout |
| 2709 | feature | view |  | built: Settings > Files "Search subfolders while typing" (off by default) searches subfolders half a second after the last key (Enter already did); the .bat part not reproduced: .bat opens via its shell class since 6633100d, so Pick an app suggests a broken .bat association on that PC; untested in the app | pressing a .bat script doesnt run it, add support for searching subfolders. |
| 2712 | bug | ops |  | fixed upstream already (see the issue 2712 note in sta.rs), issue just not closed | One hung shell call stops copy, cut and paste until restart |
| 2713 | bug | menu |  | fixed upstream already (see the issue 2713 note in sta.rs), issue just not closed | A packaged menu command that never answers leaves every later menu on Loading |
| 2718 | bug | shell |  | left: Start closes at once over a full-screen browser 9 times in 10; 1a392ad9 kept it open over games, the browser case needs the attached log and a repro to find what takes the foreground back | "Start" menu blips then despawns when prompted while an application is fullscreen |
| 2720 | bug | net |  | left: not enough detail (unreadable screenshot, no path or steps); Explorer network locations, including FTP ones (issue 2520), are listed | 网络共享文件夹相关功能失效 |
| 2723 | feature | view |  | built: Settings > Files "Continue button on folders that deny access" (off by default): a local folder that answers Access denied offers Continue, which after a question and UAC grants the account read access via icacls and reads the folder again; untested in the app | Offer a Continue prompt when opening a protected local Windows profile folder |
| 2724 | bug | integ |  | left: no detail on dialog vs drag for the Firefox case, needs dialog.log | FireFox opening file issue |
| 2725 | feature | preview |  | built: off-by-default setting sends every type with a registered thumbnail provider to the shell/Windows cache, skipping own readers and own disk cache; cache-only probe and network video timeout not done; untested in the app | Option to use Windows' thumbnail cache as the only thumbnail store (shell providers for every type, PSD and SVG included) |
| 2728 | feature | dock |  | built: "Keep the middle island thin" switch, untested in the app | Make the dock thin when a window is maximized |
| 2731 | feature | shell |  | fixed upstream already (see the issue 2731 note in layer.rs), issue just not closed | No Overview Alternative/No Win+Tab behavior when Explorer supplanted |
| 2734 | bug | perf |  | left: needs smoother sampling in glass.hlsl, which cannot be compiled or checked on this machine | Hyper-Glass uses bilinear filtering on sub-res sample, creating blocky artifacts |
| 2736 | bug | shell |  | fixed: with no Explorer Win+A opens the Dock control centre and Win+N its notifications (Win+X already fixed by 7d11e637); Win+B not done; untested in the app | Win+X doesn't produce behavior identical to right-clicking windows symbol in supplanted explorer, plus other missing shortcuts |
| 2740 | bug | ops |  | cannot do: error text only in a screenshot and a BTRFS driver is needed to reproduce | BTRFS Drives on Windows |
| 2746 | bug | shell |  | fixed upstream already (see the issue 2746 note in inuse.rs), issue just not closed | Control Centre always shows "Microphone: Discord" though Discord is not running |
| 2755 | feature | perf |  | built: setting to drop HyperGlass edge refraction on maximized/fullscreen windows, untested in the app | Add option to disable Hyper-Glass edge refractions for maximized windows |
| 2756 | bug | menu |  | fixed: upstream 5fe14995 (PR #2791) merged in; our move of stuck menu jobs to a fresh thread kept | Open with > takes too long/forever |
| 2759 | bug | dock |  | fixed: upstream 752e0276 (PR #2785) merged in; our part for Explorer mode with a hidden taskbar (#2318) kept | "Windows fly to taskbar" effect not honored while "Automatically hide dock" is enabled in shell mode |
| 2761 | bug | shell |  | fixed: upstream PR #2776 | Changing volume does not produce visuals while in shell mode |
| 2763 | feature | mac | #2765 | left: PR #2765 adds a view mode touching exhaustive switches across the Mac app; not small, cannot build | macOS: Add Gallery view (large preview + horizontal filmstrip) |
| 2764 | feature | preview |  | left: empty issue body; a 3D model viewer is a large feature with no spec | 3D model viewer |
| 2766 | feature | menu |  | built: desktop page builds "more options" from the shell desktop folder (SHGetDesktopFolder) when its folder is the user Desktop, so DesktopBackground/desktop-only handlers (NVIDIA etc.) appear; Display/Personalize duplicates hidden, untested in the app | Support for desktop context menu integrations |
| 2767 | bug | dock |  | fixed: hidden dock waits 400 ms at an edge shared with another monitor, untested in the app | Dock on the right edge with two monitors |
| 2771 | bug | dock |  | left: Edge profile badges/previews mixed; cause not found from code, needs a Windows repro with several profiles | Dock: multiple Edge profiles all show the same profile badge, and the window previews mix up the profiles |
| 2774 | bug | menu |  | left: no cause found in the code for mp3tag not opening from the menu; needs the exact menu row and a repro | mp3tag do not open |
| 2775 | bug | ? |  | fixed: upstream main e49be33a (merged in) | it puts <<.>> when i choose a place where my premiere project file wants to be created |
| 2777 | bug | ? |  | cannot do: Windows hides keys pressed in an elevated installer from a normal program | windows start menu |
| 2779 | bug | ? |  | built: drives in the sidebar can be dragged into another order (kept in drive_order; sidebar only, not Home), untested in the app | Suggestion - drag and drop SSD/HDD |
| 2780 | bug | ? |  | left: cause not found from code (the glass engine re-excludes and redraws a shown island); needs a Windows repro with the glass log, untested | Auto-hide Dock breaks transparency/material when it comes back |
| 2782 | bug | ? |  | fixed: likely cause, the desktop cover went see-through over Explorer's own icons when live wallpaper support was on; it stays opaque while Explorer shows icons, untested in the app | If I use the dock on I get duplicate desktop Icons |
| 2784 | bug | ? |  | built: Details view switch (off by default) to take items only by name or icon; rest of row is empty space, box selects only names it reaches, untested in the app | Feature Request: Filename-only selection in Details view |
