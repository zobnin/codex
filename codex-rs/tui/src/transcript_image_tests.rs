#![cfg(test)]
//! Pixel-level checks for fitting previews into terminal cells.

use super::*;
use pretty_assertions::assert_eq;

#[test]
fn padding_keeps_fitted_pixels_at_their_original_scale() {
    let pixel = |x, y| image::Rgba([x as u8, y as u8, 42, 255]);
    let toolbar = RgbaImage::from_fn(/*width*/ 299, /*height*/ 37, pixel);
    let expected = RgbaImage::from_fn(/*width*/ 300, /*height*/ 52, |x, y| {
        *toolbar
            .get_pixel_checked(x, y)
            .unwrap_or(&image::Rgba([0; 4]))
    });
    assert_eq!(
        pad_to_cells(toolbar, /*cell_width*/ 12, /*cell_height*/ 26),
        expected
    );
}

#[test]
fn sixel_output_preserves_wide_images_and_refits_to_narrow_columns() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("image.png");
    let load = |columns| {
        PreparedImage::load_for_cells(
            &local::ImageFile::at(&path).unwrap(),
            columns,
            ImageProtocol::Sixel,
            PreviewKind::Generated,
            /*cell_size*/ Some((10, 20)),
        )
        .unwrap()
        .image
    };
    let source = RgbaImage::from_fn(
        /*width*/ 300,
        /*height*/ 37,
        |x, y| image::Rgba([x as u8, y as u8, 42, 255]),
    );
    source.save(&path).unwrap();
    let image = load(30);
    assert_eq!((image.columns, image.rows), (30, 2));
    assert_eq!(image.pixels, source);
    assert_eq!(load(20).pixels.dimensions(), (200, 25));

    RgbaImage::new(900, 300).save(&path).unwrap();
    assert_eq!(load(80).pixels.dimensions(), (768, 256));
}

#[test]
fn sixel_replies_use_the_transcript_bounds_and_retain_partial_cells() {
    let preview = Preview {
        image: DynamicImage::new_rgba8(900, 600),
        size: (900, 600),
    };
    for kind in [PreviewKind::Generated, PreviewKind::Inline] {
        let fit =
            |cells| PreparedImage::fit_for_cells(&preview, 80, ImageProtocol::Sixel, kind, cells);
        assert!(fit(None).is_none());
        let prepared = fit(Some((10, 21))).unwrap();
        let image = &prepared.image;
        assert_eq!(image.pixels.dimensions(), (480, 320));
        assert_eq!((image.columns, image.rows), (48, 16));
        let narrow = prepared.for_columns(30, kind).unwrap();
        assert_eq!(narrow.pixels.dimensions(), (300, 200));
        assert_eq!((narrow.columns, narrow.rows), (30, 10));

        let mut output = Vec::new();
        image
            .draw(
                &mut output,
                Rect::new(0, 0, 48, 2),
                /*first_row*/ 14,
                KittyPlacement::Cursor(1),
            )
            .unwrap();
        // The last two rows contain 320 - 14 * 21 visible pixels.
        assert!(String::from_utf8(output).unwrap().contains("\"1;1;480;26"));
    }
}
