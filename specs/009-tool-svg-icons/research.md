# Design decisions

## Command identity

Use the exact catalogue label for the five Draw commands. The ribbon already uses that key for activation and pins. Test the mapping against the actual Draw category. The tree lookup returns generic geometry for unknown types. That default would give Rectangle and Project the wrong artwork.

## Texture size and lifetime

The existing renderer embeds each SVG once. It rasterizes white premultiplied masks with resvg. Its context cache indexes handles and failures by SVG source at one rounded pixel size. A change to that size clears the entries. At one and two pixels per point, a 16-point image uses 16 and 32 pixels per side, respectively.

Use the same logical size in the tree, buttons, rows and cursor. Apply tint during paint. Reuse the cache across frames and surfaces. A separate cursor cache or larger cursor raster would duplicate uploads. A second logical size in the current cache would cause repeated invalidation. Retain the tree's generic fallback for tree rows. For command textures, use the exact master or the command symbol.

## Button composition

Full and compact buttons share `command_button`, including pinned commands. Preserve its selectable response and the width calculation in `fit_categories`. For the full button, reserve a centred content box within the button and paint the image above the 13-point label. Size the box for the wider of the image and label. Preserve the command name in widget metadata for custom content. Compact buttons need only the image and their existing tooltip. An extra image button would split keyboard focus and the click target.

The category menu and search use horizontal rows with separate controls or location text. Compose each image and name inside the existing command button. Search ranking lives in `search.rs`; its result widgets live in `ribbon.rs`. The canvas context menu lists applicable selection commands. The five Draw commands have no entry there.

## Cursor integration

The application resolves the final tool after page controls, cancellation and point placement. Keep that timing and its repaint requests. The canvas already chooses the tool centre and fits a padded badge around obstacles. Replace only the badge contents and their measured size. A separate overlay widget would introduce another pointer region.
