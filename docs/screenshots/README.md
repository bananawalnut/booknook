# Native app screenshots

The current images show actual native Book Nook **0.2.1 build 2026112803 Release apps**, using the published archives. The newer public preview is build 2901; no new capture or installation is implied. Neither is rendered by the constrained QA host.

| Screenshot | Build | Visible data | Environment |
| --- | --- | --- | --- |
| [Current Mac welcome](macos-welcome-2803.jpg) | 2026112803 | Stock empty-library welcome | macOS 26.4.1 native app window, inactive appearance |
| [Current iPad welcome](ipad-welcome-2803.png) | 2026112803 | Stock empty-library welcome with warm-paper action text | iPad Air 13-inch (M2), iPadOS 18.6 Simulator, portrait |
| [Earlier Mac reading desk](macos-current.jpg) | 2026112801 | Synthetic EPUB, Margin note and character card | macOS 26.4.1 native app window |

The Mac capture comes from the normal installed 2803 application after its personal-library handoff. It contains no private book or account information. EXIF/XMP, Photoshop and comment metadata were removed while preserving the compressed image and ICC bytes. Its inactive-window appearance is not an enabled-control contrast measurement. The [separate Mac walkthrough](../macos-2803-workflow-evidence.json) records synthetic EPUB restore, software input, history and the verified personal-library reopen.

The current iPad capture comes from the exact published build 2803 archive at source a07c79e. Its welcome/Add workflow passed on Simulator; the image retains the original XCTest attachment bytes. Root visual review measured 6.10:1 contrast on the enabled iPad welcome and Add labels. [Capture metadata](current.json) records each executable, source commit and image hash. [Native 2803 publication](../app-2026112803-public-preview-evidence.json) retains its publication-time scope.

The last verified physical iPad installation remains [build 1802](../app-2026111802-public-preview-evidence.json). No physical update is implied. The subsequent [constrained UIKit acceptance](../constrained-uikit-2803-evidence.json) uses a separate source host; it supplies neither current image.

The older [Mac 2801 reading desk](macos-current.jpg) and [iPad 2502 reader](ipad-current.png) remain available with historical entries in current.json. Both show synthetic EPUBs and character cards. They are not current-build captures.
