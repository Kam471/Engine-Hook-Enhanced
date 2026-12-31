//! The achievements' pictures: our own drawings, one for each and one for those
//! that are covered, as small PNG files in the program. One is read and made
//! small when it is first drawn, by the thread that draws (the launcher's
//! window, the menu's worker, the counter's worker), and only those of the last
//! drawing are kept.

use std::collections::HashMap;

/// Which picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Picture {
    /// The one of this number.
    Of(u32),
    /// The one that all the covered ones share.
    Covered,
}

macro_rules! files {
    ($asked:expr, $($id:literal)*) => {
        match $asked {
            Picture::Covered => include_bytes!("pictures/hidden.png"),
            $(Picture::Of($id) => include_bytes!(concat!("pictures/", $id, ".png")),)*
            Picture::Of(_) => return None,
        }
    };
}

/// The file of `picture`; `None`: a number that is not one of them.
fn file(picture: Picture) -> Option<&'static [u8]> {
    Some(files!(
        picture,
        1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20
        21 22 23 24 25 26 27 28 29 30 31 32 33 34 35 36 37 38 39 40
        41 42 43 44 45 46 47 48 49 50 51 52 53 54 1000
    ))
}

/// The side of every file, in pixels.
const SIDE: usize = 256;
/// The bytes of a row: how it is told, then two pixels in each.
const ROW: usize = 1 + SIDE / 2;
/// The radius of the corners, as a share of the side.
const CORNER: f32 = 0.1;

/// The pixels of a file, `[red, green, blue]`: a PNG of [`SIDE`] by [`SIDE`]
/// with up to sixteen colours and its data in one piece, as all of ours are.
/// `None`: another kind of file.
fn read(file: &[u8]) -> Option<Vec<[f32; 3]>> {
    /// 256 by 256, four bits each, by a table of colours, not interlaced.
    const HEAD: [u8; 13] = [0, 0, 1, 0, 0, 0, 1, 0, 4, 3, 0, 0, 0];
    let mut rest = file.strip_prefix(b"\x89PNG\r\n\x1a\n")?;
    let (mut head, mut colours, mut data) = (None, None, None);
    while let Some((size, after)) = rest.split_first_chunk::<4>() {
        let size = u32::from_be_bytes(*size) as usize;
        let (kind, after) = after.split_first_chunk::<4>()?;
        let part = after.get(..size)?;
        match kind {
            b"IHDR" => head = Some(part),
            b"PLTE" => colours = Some(part),
            b"IDAT" if data.is_some() => return None,
            b"IDAT" => data = Some(part),
            _ => {}
        }
        // The part's own checksum follows it.
        rest = after.get(size + 4..)?;
    }
    if head? != HEAD {
        return None;
    }
    let colours: Vec<[f32; 3]> = colours?.chunks_exact(3).map(|c| [c[0], c[1], c[2]].map(f32::from)).collect();
    let mut rows = vec![0; ROW * SIDE];
    if libdeflater::Decompressor::new().zlib_decompress(data?, &mut rows).ok()? != rows.len() {
        return None;
    }
    let mut out = Vec::with_capacity(SIDE * SIDE);
    let mut above = [0; ROW];
    for row in rows.chunks_exact_mut(ROW) {
        // Each byte is told as its difference from those left of it and above it.
        for at in 1..ROW {
            let (left, up, corner) = if at == 1 { (0, above[1], 0) } else { (row[at - 1], above[at], above[at - 1]) };
            let near = match row[0] {
                0 => 0,
                1 => left,
                2 => up,
                3 => ((u16::from(left) + u16::from(up)) / 2) as u8,
                4 => nearest(left, up, corner),
                _ => return None,
            };
            row[at] = row[at].wrapping_add(near);
        }
        above.copy_from_slice(row);
        for two in &row[1..] {
            out.push(*colours.get(usize::from(two >> 4))?);
            out.push(*colours.get(usize::from(two & 15))?);
        }
    }
    Some(out)
}

/// The one of the three neighbours nearest to `left + up - corner` (Paeth).
fn nearest(left: u8, up: u8, corner: u8) -> u8 {
    let [a, b, c] = [left, up, corner].map(i16::from);
    let (to_left, to_up, to_corner) = ((b - c).abs(), (a - c).abs(), (a + b - 2 * c).abs());
    if to_left <= to_up && to_left <= to_corner {
        left
    } else if to_up <= to_corner {
        up
    } else {
        corner
    }
}

/// The pixels of a line of [`SIDE`] that pixel `at` of `side` covers, each with
/// its share of it.
fn covers(at: usize, side: usize) -> impl Iterator<Item = (usize, f32)> {
    let step = SIDE as f32 / side as f32;
    let (from, to) = (at as f32 * step, (at + 1) as f32 * step);
    (from as usize..(to.ceil() as usize).min(SIDE)).map(move |i| (i, ((to.min((i + 1) as f32) - from.max(i as f32)) / step).max(0.0)))
}

/// `pixels` at `side` by `side`, each the mean of what it covers.
fn shrink(pixels: &[[f32; 3]], side: usize) -> Vec<u32> {
    let mean = |line: &dyn Fn(usize) -> [f32; 3], at: usize| {
        covers(at, side).fold([0.0; 3], |sum: [f32; 3], (i, share)| {
            let one = line(i);
            [0, 1, 2].map(|c| sum[c] + one[c] * share)
        })
    };
    let mut narrow = Vec::with_capacity(SIDE * side);
    for row in pixels.chunks_exact(SIDE) {
        narrow.extend((0..side).map(|x| mean(&|i| row[i], x)));
    }
    let mut out = Vec::with_capacity(side * side);
    for y in 0..side {
        for x in 0..side {
            let [r, g, b] = mean(&|i| narrow[i * side + x], y).map(|c| (c.round() as u32).min(255));
            out.push(corner(x, y, side) << 24 | r << 16 | g << 8 | b);
        }
    }
    out
}

/// How much of a pixel is inside the round corners, 0 to 255.
fn corner(x: usize, y: usize, side: usize) -> u32 {
    let (half, radius) = (side as f32 / 2.0, side as f32 * CORNER);
    let past = |at: usize| ((at as f32 + 0.5 - half).abs() - (half - radius)).max(0.0);
    ((radius + 0.5 - past(x).hypot(past(y))).clamp(0.0, 1.0) * 255.0) as u32
}

struct Kept {
    pixels: Vec<u32>,
    /// Drawn since the last [`Pictures::sweep`].
    used: bool,
}

/// The pictures of the last drawing, at the size they are drawn at.
#[derive(Default)]
pub struct Pictures {
    kept: HashMap<(Picture, usize), Kept>,
}

impl Pictures {
    /// `picture` at `side` by `side` pixels, `0xAARRGGBB`, not premultiplied.
    /// `None`: there is no such picture.
    pub fn at(&mut self, picture: Picture, side: usize) -> Option<&[u32]> {
        use std::collections::hash_map::Entry;
        let kept = match self.kept.entry((picture, side)) {
            Entry::Occupied(kept) => kept.into_mut(),
            Entry::Vacant(place) => place.insert(Kept { pixels: shrink(&read(file(picture)?)?, side), used: true }),
        };
        kept.used = true;
        Some(&kept.pixels)
    }

    /// A drawing ended: those it did not show are let go.
    pub fn sweep(&mut self) {
        self.kept.retain(|_, kept| std::mem::take(&mut kept.used));
    }

    /// The memory of those kept, in bytes.
    pub fn bytes(&self) -> usize {
        self.kept.values().map(|kept| kept.pixels.len() * size_of::<u32>()).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::super::ALL;
    use super::*;

    #[test]
    fn every_one_has_a_picture_of_its_own() {
        let mut seen = std::collections::HashSet::new();
        for picture in ALL.iter().map(|a| Picture::Of(a.id)).chain([Picture::Covered]) {
            let pixels = read(file(picture).expect("a file")).unwrap_or_else(|| panic!("{picture:?} cannot be read"));
            assert_eq!(pixels.len(), SIDE * SIDE);
            assert!(seen.insert(shrink(&pixels, 48)), "{picture:?} is twice there");
        }
        assert!(file(Picture::Of(55)).is_none() && Pictures::default().at(Picture::Of(0), 48).is_none());
    }

    #[test]
    fn a_smaller_one_is_the_mean_of_what_it_covers() {
        // Left half black, right half white.
        let pixels: Vec<[f32; 3]> = (0..SIDE * SIDE).map(|i| [if i % SIDE < SIDE / 2 { 0.0 } else { 255.0 }; 3]).collect();
        for side in [1, 3, 45, 56, 132, SIDE, 300] {
            let small = shrink(&pixels, side);
            assert_eq!(small.len(), side * side);
            let row = &small[side / 2 * side..][..side];
            if side > 1 {
                assert_eq!((row[0] & 0xFF_FFFF, row[side - 1] & 0xFF_FFFF), (0, 0xFF_FFFF), "{side}");
            }
            if side % 2 == 1 {
                assert_eq!(row[side / 2] & 0xFF, 0x80, "{side}: half of each");
            }
            for at in 0..side {
                assert!((covers(at, side).map(|(_, share)| share).sum::<f32>() - 1.0).abs() < 1e-3, "{side}");
            }
        }
        let small = shrink(&pixels, 56);
        assert_eq!((small[0] >> 24, small[56 * 28 + 28] >> 24), (0, 255), "round corners");
    }

    #[test]
    fn only_those_of_the_last_drawing_are_kept() {
        let mut pictures = Pictures::default();
        for id in 1..=10 {
            assert!(pictures.at(Picture::Of(id), 44).is_some());
        }
        pictures.sweep();
        assert_eq!(pictures.bytes(), 10 * 44 * 44 * 4);
        let _ = pictures.at(Picture::Of(3), 44);
        pictures.sweep();
        assert_eq!(pictures.bytes(), 44 * 44 * 4);
        pictures.sweep();
        assert_eq!(pictures.bytes(), 0);
    }

    #[test]
    fn a_damaged_file_is_no_picture() {
        let whole = file(Picture::Covered).unwrap();
        assert!(read(whole).is_some());
        for end in [0, 7, 20, 60, whole.len() / 2] {
            assert!(read(&whole[..end]).is_none(), "{end}");
        }
        let mut other = whole.to_vec();
        other[8 + 8 + 8] = 8;
        assert!(read(&other).is_none(), "another depth");
    }
}
