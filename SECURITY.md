# Security policy

## Reporting a vulnerability

Please **do not open a public issue**. Email [contact@acecyber.id.vn](mailto:contact@acecyber.id.vn) with:

- the ColoaNAS version (shown at the top of the web UI) and the board
- what an attacker can do, and what access they need first
- steps or a proof of concept that reproduces it

ColoaNAS is maintained by one person. We will work with you on a fix and credit you in the release notes if you wish.

*Có thể viết báo cáo bằng tiếng Việt.*

## Supported versions

Only the [latest release](../../releases/latest) gets fixes. Devices update over the air by default.

## What we care about most

- Getting past login, session or CSRF checks
- Making the root helper do something outside its fixed operation list, or escalating from the `nas` user to root
- Reading or writing outside the data disk through the file manager or shares
- Installing an update bundle that is unsigned, altered or signed with another key
- Reaching the NAS from outside the allowed networks while the firewall is on

## Outside the threat model

- Someone with physical access: the SD card and data disks are **not encrypted**, and a file on the boot partition can reset the admin account by design
- The browser warning for the self-signed certificate (compare the fingerprint shown under **Bảo mật**)
- Exposing the web UI directly to the internet; use a VPN instead

Test only on devices you own or have written permission to test.
