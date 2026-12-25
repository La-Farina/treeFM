# v0.2.2

- Sorts directory entries alphabetically, case-insensitively, with a deterministic byte-order tie-break.
- Applies sorting independently at each expanded directory level without heap allocation.
- Preserves Enter selection, d-to-Trash, confirmed D permanent deletion, colors, navigation, and QGSP PNG/JPEG/animated-GIF previews.

# v0.2.1

- Enter selects or deselects the highlighted file or directory for follow-up actions.
- d moves the selected item to the desktop Trash using XDG Trash metadata.
- D permanently deletes the selected item after explicit confirmation.
- Preserves the existing navigation, colors, and QGSP PNG/JPEG/animated-GIF previews.

# v0.2.0

- Freestanding Rust runtime and direct Linux syscalls.
- File-type colors, metadata and text previews.
- Root, home, parent and Trash navigation.
- Native QGSP image and animated GIF previews with resource cleanup.
- Development benchmark: 64 KiB RSS and PSS before final navigation update.
