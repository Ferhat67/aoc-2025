use std::fs::read_to_string;

pub fn day09() {


    let tiles: Vec<(i64, i64)> = read_to_string("src/day09/input.txt").unwrap()
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() {
                return None;
            }
            let mut parts = line.split(',');
            let x = parts.next()?.parse().ok()?;
            let y = parts.next()?.parse().ok()?;
            Some((x, y))
        })
        .collect();

    let part1 = find_largest_rectangle(&tiles).to_string();
    let part2 = find_largest_valid_rectangle(&tiles).to_string();

    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}

fn find_largest_rectangle(tiles: &[(i64, i64)]) -> usize {
    let mut max_area = 0;

    for i in 0..tiles.len() {
        let (x1, y1) = tiles[i];
        for j in (i + 1)..tiles.len() {
            let (x2, y2) = tiles[j];

            if x1 != x2 && y1 != y2 {
                let width = (x2 - x1).abs() + 1;
                let height = (y2 - y1).abs() + 1;
                max_area = max_area.max((width * height) as usize);
            }
        }
    }

    max_area
}

fn find_largest_valid_rectangle(tiles: &[(i64, i64)]) -> usize {
    if tiles.is_empty() {
        return 0;
    }

    let segments = build_polygon_segments(tiles);
    let mut max_area = 0;

    for i in 0..tiles.len() {
        let (x1, y1) = tiles[i];
        for j in (i + 1)..tiles.len() {
            let (x2, y2) = tiles[j];

            if x1 != x2 && y1 != y2 {
                let width = (x2 - x1).abs() + 1;
                let height = (y2 - y1).abs() + 1;
                let area = (width * height) as usize;

                if area > max_area && is_rectangle_inside_polygon(x1, y1, x2, y2, &segments) {
                    max_area = area;
                }
            }
        }
    }

    max_area
}

fn build_polygon_segments(tiles: &[(i64, i64)]) -> Vec<((i64, i64), (i64, i64))> {
    (0..tiles.len())
        .map(|i| (tiles[i], tiles[(i + 1) % tiles.len()]))
        .collect()
}

fn is_rectangle_inside_polygon(
    x1: i64,
    y1: i64,
    x2: i64,
    y2: i64,
    segments: &[((i64, i64), (i64, i64))],
) -> bool {
    let (min_x, max_x) = (x1.min(x2), x1.max(x2));
    let (min_y, max_y) = (y1.min(y2), y1.max(y2));

    // Check if any polygon edge cuts through the rectangle
    for &((sx1, sy1), (sx2, sy2)) in segments {
        if sx1 == sx2 {
            // Vertical edge
            if sx1 > min_x && sx1 < max_x {
                let seg_y_min = sy1.min(sy2);
                let seg_y_max = sy1.max(sy2);
                if min_y.max(seg_y_min) < max_y.min(seg_y_max) {
                    return false;
                }
            }
        } else {
            // Horizontal edge
            if sy1 > min_y && sy1 < max_y {
                let seg_x_min = sx1.min(sx2);
                let seg_x_max = sx1.max(sx2);
                if min_x.max(seg_x_min) < max_x.min(seg_x_max) {
                    return false;
                }
            }
        }
    }

    // Use ray casting to check if rectangle center is inside polygon
    let center_x = (min_x + max_x) as f64 / 2.0;
    let center_y = (min_y + max_y) as f64 / 2.0;

    let mut intersections = 0;
    for &((sx1, sy1), (sx2, sy2)) in segments {
        if sx1 == sx2 {
            let edge_x = sx1 as f64;
            if edge_x > center_x {
                let edge_y_min = sy1.min(sy2) as f64;
                let edge_y_max = sy1.max(sy2) as f64;
                if center_y > edge_y_min && center_y < edge_y_max {
                    intersections += 1;
                }
            }
        }
    }

    intersections % 2 == 1
}