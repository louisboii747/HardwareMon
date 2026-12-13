# HardwareMon transition

The HyperFrames source is a 7.5-second architecture announcement, using the HardwareMon blue palette. The README embeds a separate, locally generated animated GIF preview. The GIF is not a HyperFrames export.

To render the editable composition, install Node.js 22 or newer, Chrome and FFmpeg, then run from this directory:

```sh
npx hyperframes lint
npx hyperframes validate
npx hyperframes inspect
npx hyperframes render --fps 30 --output ../transition.mp4
ffmpeg -i ../transition.mp4 -vf "fps=12,scale=720:-1:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse" -loop 0 ../transition.gif
```

Review the video before replacing the inline preview. The HyperFrames CLI was unavailable in the editing environment, so its lint, validation, inspection and MP4 export have not been run.

The still-readable SVG is also available at [transition.svg](../transition.svg).

Reference: https://github.com/heygen-com/hyperframes
