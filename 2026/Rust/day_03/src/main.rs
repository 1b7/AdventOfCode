use std::collections::HashSet;

fn main() {
    let mut points = HashSet::new();

    include_str!("../../../input/03")
        .lines()
        .enumerate()
        .for_each(|(row, line)| {
            line.char_indices().for_each(|(col, chr)| {
                match chr {
                    '#' => { points.insert((row, col)); }
                    _ => ()
                }
            });
        });

    let (p1, p2) = find_squares(points);
    println!("Part 1: {p1}\nPart 2: {p2}");
}

fn find_squares(points: HashSet<(usize, usize)>) -> (usize, usize) {
    let mut points_vec = points.iter().collect::<Vec<_>>();
    points_vec.sort_unstable_by_key(|a| a.0 + a.1);

    let mut grid_aligned_squares = 0;
    let mut squares = 0;

    for i in 0..points_vec.len() {
        for j in (i + 1)..points_vec.len() {
            for k in (j + 1)..points_vec.len() {
                if i == j || j == k || i == k { continue; }

                let (a, b, c) = (points_vec[i], points_vec[j], points_vec[k]);

                let ab = (a.0.abs_diff(b.0)).pow(2) + (a.1.abs_diff(b.1)).pow(2);
                let bc = (b.0.abs_diff(c.0)).pow(2) + (b.1.abs_diff(c.1)).pow(2);
                let ac = (a.0.abs_diff(c.0)).pow(2) + (a.1.abs_diff(c.1)).pow(2);

                if ab == ac && ab + ac == bc {
                    let d = (b.0 + (a.0.abs_diff(c.0)), b.1 + (a.1.abs_diff(c.1)));

                    if points.contains(&d) {
                        squares += 1;

                        if a.0 == b.0 || a.1 == b.1 {
                            grid_aligned_squares += 1;
                        }
                    }
                }

            }
        }
    }

    (grid_aligned_squares, squares)
}
