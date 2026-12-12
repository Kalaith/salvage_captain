# Salvage Captain TODO

## Desktop display validation

- [ ] Verify the windowed 1920x1080 client and pointer alignment on a display
  whose work area can contain the decorated window. This project requests
  1920x1080; on the current Windows host its default hidden window capture is
  1904x1022. The fullscreen capture reaches 1920x1080, and the compact
  1280x720 settings and port captures remain legible. Do not oversize or move
  a window off-screen to work around this host limit.
- [ ] Exercise applying and canceling the fullscreen setting through normal
  native input, then confirm its saved value on a fresh launch. This run
  reviewed hidden captures and settings routes in code, but did not click
  controls or alter the saved preference.
