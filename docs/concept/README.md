# From silhouette to cursor

## Early Unicat studies

![Unicat character sheet with coat swatches and a portrait](unicat-sheet.webp)

![Standing and seated studies from several angles](unicat-gallery.jpg)

These AI-assisted studies predate the cursor. The sheet preserves the
original 1672 × 941 canvas in WebP. The gallery collects alternate views
of the coat, paws and tail. The Blender build of version 0.2.0 used neither image as a texture.

## First cursor sketch

The first cursor sketch put the kitten beside a dot so the click target would
stay easy to find. The white chest and socks helped separate the paws
from the body as the kitten moved.

<img src="tuxedo.webp" width="360" alt="Early sitting kitten with tall ears, gold ring eyes, a white chest and white paws beside a black dot">

## Pose studies

![Eight proposed poses for a tuxedo kitten, from sitting to sleeping](poses.webp)

Read each row from left to right. The upper row explores sitting, running,
batting and grabbing the dot. The lower row explores rolling, dizziness,
getting sleepy and curling up. Grabbing, rolling and dizziness remain
sketches. The native cursor runs, turns, bats, sits, lies down and sleeps.

## What changed at cursor size

The finished kitten has a shorter face and smaller ears. Amber crescents
replace the full gold rings. Whiskers extend beyond the cheeks, and the
white patch starts at the chest. Keeping the chin dark avoids a pale arc
that looked like a frown at small sizes.

![The paper kitten chases the yarn, bats it and settles down](https://github.com/yebei199/mewstep/releases/download/v0.4.0/preview.webp)

The two AI-assisted cursor sketches document the design process.
The kitten of version 0.2.0 came from a Blender rig and a drawn portrait. The
[artwork pipeline](../../art/README.md) now draws it from joints in code. Neither
reads these images.

## External references

[Cat Cursor by Bitan](https://www.catcursor.space/) inspired the pointer
interaction. Eadweard Muybridge’s [cat changing from a trot to a gallop](https://commons.wikimedia.org/wiki/File:Cat_trotting,_changing_to_a_gallop.gif)
helped us study the timing of the stride and tail. These references are
linked separately and remain outside the project's license.

## The paper kitten

The [pose sheet](paper-poses.webp) and the [gallop sheet](paper-gallop.webp) were
generated with OpenAI's image model from the earlier kitten. They set the
proportions, the cream gaps and the white border. The joints in
[art/paper](../../art/README.md#the-paper-kitten) were measured on them. No pixel of
either sheet is part of the theme.

## The needle

![Eight scenes with a knitting needle as the pointer and a thread that leads to a small ball](needle.webp)

Drawn by an image model as targets for the pointer that ships since 0.4.0.
The bottom row checks whether the point is still easy to find at cursor size.

![Six knitted things hanging from the needle, among them a small scarf with a cream stripe](scarf.webp)

The scarf at B was built.
