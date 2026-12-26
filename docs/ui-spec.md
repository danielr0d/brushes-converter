# UI spec

Look: claymorphism with a Y2K web feel — puffy pastel surfaces, gel buttons,
bubbles and sparkles over a sky gradient. The code lives in `src/app`.

## Surfaces

egui 0.27 has no inset shadows or gradients, so full CSS claymorphism isn't
available. Every raised surface is drawn by `clay::paint_clay` as, back to
front:

1. a soft blue shadow (cards, panels, pink buttons);
2. a solid lip, 1–3 px below the body;
3. the body, a vertical gradient, light on top;
4. a white rim along the top edge;
5. on buttons and chips, a glossy highlight over the top half.

Pressed buttons sink onto their lip. Dashed outlines are kept for two things
only: the drop zone and the focused brush card.

## Colors and type

Tokens are in `theme.rs`: sky `#93CEF2` → `#D6F0FF`, cream `#FFFDF7` →
`#FFF3DF`, pink `#FFB9CB` → `#F28DA6`, orange `#FBC389` → `#F4A259`, ink
`#4B3F36`. Titles use Fredoka SemiBold; everything else uses Nunito, SemiBold
or ExtraBold.

## Brush previews

Most tips are white on transparency, and many are thin or faint, so the raw
image can't be seen on a cream card. `RasterImage::to_preview` therefore:

1. takes the same mask the `.abr` exporter uses (alpha, or luminance for
   opaque images);
2. crops it to the painted area;
3. scales it down to at most 160 px;
4. stretches the contrast so the densest pixel is solid, with a 0.6 gamma to
   recover thin strokes washed out by the scaling;
5. paints it in ink `#4B3F36`.

This only affects what is shown on screen. Exports always use the original
image. The preview shows shape, not the tip's real opacity.

## States

| State | What is shown |
|---|---|
| Empty | Drop zone, readable formats, status footer |
| Loaded | File name and app, brush grid, details panel, export bar |
| Exported | Green notice with the destination and "Show in folder" |
| Error | Red notice; brushes already loaded stay loaded |

Unchecked brushes are drawn at 55% opacity and left out of the export. With
nothing checked, the export button reads "Pick some brushes" and does nothing.

## Window size

Default 880×640, minimum 560×420. The details panel is hidden when the content
is narrower than 640 px, and the export bar uses two rows below 780 px. On
short windows the drop zone omits the cloud.
