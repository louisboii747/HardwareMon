# HardwareMon transition

Editable 7.5-second HyperFrames composition for the next-generation announcement. It illustrates the planned architecture, not a finished interface.

With Node.js, Chrome and FFmpeg available, run these commands from this directory:

```sh
npx hyperframes lint
npx hyperframes check
npx hyperframes render --format gif --fps 15 --output ../transition.gif
npx hyperframes render --output ../transition.mp4
```

The GIF is intended for inline GitHub README playback. After checking the rendered output, change the README image path to `assets/branding/transition.gif` and commit the GIF. The existing `transition.svg` is a self-contained preview with a short vector animation and a readable static fallback. The HyperFrames composition has not been rendered or linted yet.

Reference: https://github.com/heygen-com/hyperframes
