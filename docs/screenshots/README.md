# Native app screenshots

These are actual native Book Nook **0.2.1 Release apps**. The current images are not rendered by the constrained QA host.

| Screenshot | Build | Visible data | Environment |
| --- | --- | --- | --- |
| [macOS reading desk](macos-current.jpg) | 2026112801 | The Quiet Library EPUB, a Margin note and character card in a synthetic desk | macOS 26.4.1 native app window |
| [Current iPad welcome](ipad-welcome-2803.png) | 2026112803 | Stock empty-library welcome with warm-paper action text | iPad Air 13-inch (M2), iPadOS 18.6 Simulator, portrait |

The Mac capture remains the independently verified normal build 2801 from source 56e3232. The iPad capture comes from the exact published build 2803 archive at source a07c79e. Its welcome/Add workflow passed on Simulator; the image retains the original XCTest attachment bytes. The root visual review measured 6.10:1 contrast on the enabled welcome and Add labels. [Capture metadata](current.json) records each executable, source commit and image hash. [Mac 2801 workflows](../macos-2801-workflow-evidence.json) and [native 2803 publication](../app-2026112803-public-preview-evidence.json) preserve their distinct scopes.

The last verified physical iPad installation remains [build 1802](../app-2026111802-public-preview-evidence.json). No physical iPad update is implied. At publication, the separate 820×400 source-based host failed three assertions and its maximum-text case did not run. Those tests do not supply the screenshot above.

The [earlier build 2502 reader image](ipad-current.png) and its historical entry in current.json remain available. It shows the actual older stock reader with a synthetic EPUB and character card. It is not the current iPad preview image.
