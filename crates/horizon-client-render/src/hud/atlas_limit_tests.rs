//! The HUD atlas limit follows the device's `max_texture_dimension_2d` up to
//! [`MAX_ATLAS_SIDE`] (issue #25629): every GPU used to be clamped to
//! [`MAX_ATLAS_SIZE`] (16384), so a high-resolution server pack whose
//! HUD/font sprites need more than a 16384 side failed the whole reload
//! instead of laying out up to the device's 32768.
use super::*;

/// A column of 8192-wide HUD/font sheets: two cannot share a 16384-wide shelf
/// row (8192 + 1 + 8192 = 16385), so 21 sheets of 1024 rows reach about 21504,
/// past 16384 but within 32768. The pixels are empty because the layout reads
/// only the sizes, and this many real texels would be hundreds of MiB.
#[test]
fn a_32768_device_lays_out_a_pack_past_the_16384_clamp() {
    let mut images: Vec<PackedImage> = (0..20)
        .map(|i| (format!("gui/container/big{i}"), 8192, 1024, Vec::new()))
        .collect();
    images.push(("font/big".to_owned(), 8192, 1024, Vec::new()));
    images.sort_by(|a, b| b.2.cmp(&a.2).then(b.1.cmp(&a.1)));

    // A device reporting 32768 is no longer clamped to 16384, and the pack
    // lays out within that side.
    note_atlas_limit(32768);
    assert_eq!(atlas_limit(), 32768);
    let (width, _, glyph_region) =
        HudAtlas::layout(&images, &HashSet::new(), atlas_limit()).unwrap();
    assert!(width <= 32768);
    assert!(
        glyph_region > 16384,
        "the set must need more than a 16384 side ({glyph_region})"
    );
    assert!(
        glyph_region + GLYPH_ROWS <= 32768,
        "but fit within the device's 32768"
    );

    // The same set still needs the halving fallback on a 16384 device: the
    // plain layout does not fit it there.
    note_atlas_limit(16384);
    assert_eq!(atlas_limit(), 16384);
    assert!(
        HudAtlas::layout(&images, &HashSet::new(), atlas_limit()).is_err(),
        "the same set must not fit a 16384 atlas"
    );

    // Leave the fallback in place for whatever runs next.
    note_atlas_limit(MAX_ATLAS_SIZE);
}
