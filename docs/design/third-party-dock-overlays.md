# Third-party dock overlay host

RustyFiles exposes the visible right island as an opt-in Win32 host for small
third-party overlays. This is separate from the hidden `Shell_TrayWnd` tray
proxy, which exists only to preserve shell notification-area compatibility.

## Discovery

Enumerate top-level windows and look for the following window properties:

| Property | Meaning |
|---|---|
| `RustyFiles.Dock.OverlayHostVersion` | Protocol version, currently `1`. |
| `RustyFiles.Dock.RightIsland` | Marker; value `1` identifies the right island. |
| `RustyFiles.Dock.GlassX` | Visible glass left edge, client-relative device pixels. |
| `RustyFiles.Dock.GlassY` | Visible glass top edge, client-relative device pixels. |
| `RustyFiles.Dock.GlassWidth` | Visible glass width, device pixels. |
| `RustyFiles.Dock.GlassHeight` | Visible glass height, device pixels. |

Each value is stored as a pointer-sized integer in a Win32 window property.
The stored integer is the represented value plus one, so a real zero is
distinct from a missing property. Consumers subtract one after reading it.
The glass rectangle is relative to the island's client area, not the larger
outer window rectangle.

The primary marker lets a consumer choose the home dock when several displays have RustyFiles islands. The HWND is the visible right island itself. A consumer can create a
non-activating child overlay and position it within the published glass
rectangle. The overlay should not take focus, should not intercept pointer
input, and should not assume the HWND survives a dock restart or display
change.

## Lifetime and refresh

Properties are published after the island is created and after layout or
side-island squeeze changes. They are removed before the island is closed;
Windows also removes window properties when the HWND is destroyed.

Consumers should rediscover the host periodically and validate the HWND
before using it. Hidden islands should be ignored. The dock may recreate an
island when displays change, so consumers must reattach when the old HWND
disappears and must not cache it across process restarts.

The properties describe the visible glass only. They do not promise a stable
window class, title, process-local identifier, or a generic plugin interface.

## Compatibility

Version `1` is a small, read-only discovery contract. RustyFiles retains
ownership of the island window and its layout. Third-party overlays are
responsible for their own window lifetime and must not modify the host's
styles, region, z-order, or input behavior.
