/*
 * CCC '17 S3 - Nailed It!
 * https://dmoj.ca/problem/ccc17s3
 */

const MAX_PLANK_SIZE: usize = 2000;

fn main() {
    let mut plank_sizes = vec![0; 1 + MAX_PLANK_SIZE];
    let mut plank_areas = vec![0; 1 + MAX_PLANK_SIZE * 2];
    let mut buffer = String::new();

    /* Read the plank dimensions. */
    std::io::stdin().read_line(&mut buffer).unwrap();
    buffer.clear();
    std::io::stdin().read_line(&mut buffer).unwrap();

    /* Parse the possible plank dimensions. */
    let plank_dims = buffer
        .trim_end()
        .split_whitespace()
        .filter_map(|x| x.parse::<usize>().ok())
        .collect::<Vec<usize>>();

    /* Record the occurances of each length. */
    for plnk_dm in plank_dims.iter() {
        plank_sizes[*plnk_dm] += 1;
    }

    /* Test the different combinations of the plank lengths. */
    for lengt in 0..=MAX_PLANK_SIZE {
        for width in lengt..=MAX_PLANK_SIZE {
            plank_areas[lengt + width] += if lengt == width {
                plank_sizes[lengt] / 2
            } else {
                std::cmp::min(plank_sizes[lengt], plank_sizes[width])
            };
        }
    }

    /* Calculate the final variables and show them. */
    let max_plank_area = plank_areas.iter().max().unwrap();
    let total_at_max = plank_areas.iter().filter(|x| *x == max_plank_area).count();
    println!("{} {}", max_plank_area, total_at_max);
}
