//! Two scans label Boolean images using four-neighbor adjacency.
fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

/// Return compact IDs ordered by the first pixel of each component; zero is background.
pub fn label(image: &[Vec<bool>]) -> Result<Vec<Vec<usize>>, &'static str> {
    let width = image.first().map_or(0, Vec::len);
    if image.iter().any(|row| row.len() != width) {
        return Err("image must be rectangular");
    }
    let mut labels = vec![vec![0; width]; image.len()];
    let mut parent = vec![0];
    for (y, row) in image.iter().enumerate() {
        for (x, &active) in row.iter().enumerate() {
            if !active {
                continue;
            }
            let north = if y == 0 { 0 } else { labels[y - 1][x] };
            let west = if x == 0 { 0 } else { labels[y][x - 1] };
            labels[y][x] = match (north, west) {
                (0, 0) => {
                    let fresh = parent.len();
                    parent.push(fresh);
                    fresh
                }
                (a, 0) | (0, a) => a,
                (a, b) => {
                    let a = root(&mut parent, a);
                    let b = root(&mut parent, b);
                    parent[a.max(b)] = a.min(b);
                    a.min(b)
                }
            };
        }
    }

    let mut canonical = vec![0; parent.len()];
    let mut next = 1;
    for row in &mut labels {
        for value in row.iter_mut().filter(|value| **value != 0) {
            let r = root(&mut parent, *value);
            if canonical[r] == 0 {
                canonical[r] = next;
                next += 1;
            }
            *value = canonical[r];
        }
    }
    Ok(labels)
}

fn oracle(image: &[Vec<bool>]) -> Vec<Vec<usize>> {
    use std::collections::VecDeque;
    let h = image.len();
    let w = image.first().map_or(0, Vec::len);
    let mut out = vec![vec![0; w]; h];
    let mut group = 0;
    for y in 0..h {
        for x in 0..w {
            if !image[y][x] || out[y][x] != 0 {
                continue;
            }
            group += 1;
            out[y][x] = group;
            let mut q = VecDeque::from([(y, x)]);
            while let Some((r, c)) = q.pop_front() {
                for (nr, nc) in [(r.wrapping_sub(1), c), (r + 1, c),
                                 (r, c.wrapping_sub(1)), (r, c + 1)] {
                    if nr < h && nc < w && image[nr][nc] && out[nr][nc] == 0 {
                        out[nr][nc] = group;
                        q.push_back((nr, nc));
                    }
                }
            }
        }
    }
    out
}

fn verify_masks() {
    for mask in 0..(1u32 << 16) {
        let image: Vec<Vec<bool>> = (0..4)
            .map(|y| (0..4).map(|x| mask & (1 << (4*y + x)) != 0).collect())
            .collect();
        assert_eq!(label(&image).unwrap(), oracle(&image), "mask={mask}");
    }
    assert_eq!(label(&[]).unwrap(), Vec::<Vec<usize>>::new());
    assert_eq!(label(&[vec![], vec![]]).unwrap(), vec![vec![], vec![]]);
    assert!(label(&[vec![true], vec![]]).is_err());
}

#[test]
fn exhaustive_masks() {
    verify_masks();
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => {
            let image = [vec![true, false, true, false], vec![true, true, true, false],
                         vec![false, false, false, true]];
            for row in label(&image).unwrap() {
                let numbers: Vec<_> = row.iter().map(usize::to_string).collect();
                println!("{}", numbers.join(" "));
            }
        }
        [arg] if arg == "--test" => {
            verify_masks();
            println!("65536 rectangular 4x4 masks matched the flood-fill oracle.");
        }
        _ => {
            eprintln!("usage: components [--test]");
            std::process::exit(2);
        }
    }
}
