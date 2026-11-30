# Deferred qualification

The user deferred the iPad, account and Pencil checks when authorizing SDK 0.4.3 and app build 2026112901 publication on November 29, 2026. These production-MVP and follow-up checks remain open. Passing archive, source or Simulator checks does not close them.

| Check | Required evidence before closure | Existing DevGraph issue |
| --- | --- | --- |
| Physical iPad update | Provision/sign the normal app, preserve its existing library and drawing data, install and reopen build 2901 on available hardware. Preserve the user’s orientation. The last verified physical installation is build 1802. | `booknook-local-install-renewal` |
| Current iPad input | Finger Scribble, attached keyboard/IME, exact undo/redo, save and cold reopen on the current build. Historical input results retain their original build scope. | `booknook-physical-keyboard-ime`, `booknook-hands-on-workflows` |
| Pencil | A working Pencil; writing, palm/finger arbitration, original strokes, note ordering and reading context through scrolling, zoom, rotation/reflow and reopen. Ambiguous placement must retain an explicit marker and original context. | `booknook-physical-ink` |
| Kindle | Real account/catalog import, accessible purchased content where supplied, duplicate imports, unavailable content and expired access. Configure through Book Nook. | `booknook-kindle-live` |
| Audible | Real login/MFA/registration, secure storage and current listening positions, with explicit freshness and edition alignment. Playback stays in Audible; non-public integration availability remains a gate. | `booknook-audible-live` |
| Goodreads browser (follow-up) | Real sign-in through the contained browser and account-backed workflow acceptance. The original MVP’s Goodreads CSV import already has acceptance evidence; live browser sign-in is a separate follow-up. | `booknook-hands-on-workflows` |
| Castalia | Genuine issuer/holder trust and explicit operational consent, plus the external Wallet/Transfer generic action-signing adapter. Recovery-vector compatibility and app-local custody do not establish live delegation. | `booknook-castalia-live` |

Real account setup belongs in the application and secure storage. Passwords, signing keys and recovery secrets are not requested in chat. Nostr transport keys, directory attribution and operational permission remain distinct. Apple development provisioning is separate from Castalia signing.

Authorized remote Nostr/private-group exchange, physical multi-device synchronization and conflicts, healthy macOS 14/iPadOS 17 runtimes, VoiceOver and sustained use also remain open in the existing backlog. TestFlight/App Store/notarization remain optional distribution work. [Full-plan audit](PLAN-ACCEPTANCE.md) · [Delivery](DELIVERY.md) · [Existing DevGraph records](DEVGRAPH.md)

This file records the deferral without changing DevGraph statuses, creating grants or claiming acceptance. The previously approved description-only DevGraph transaction remains its own historical checkpoint.
