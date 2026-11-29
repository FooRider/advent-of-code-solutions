use std::collections::HashSet;

const RECIPE_CHUNK_SIZE: usize = 64;
type Recipe = [u64; 8];
type Point = (i32, i32);
type Image = HashSet<Point>;

fn main() {
    let (recipe, image ) = parse(include_str!("../input.txt"));
    let mut image = image;
    for _ in 0..2 {
        image = step(&image, &recipe);
    }

    println!("Part 1: {}", image.len()); // 5372 too low
}

fn parse(input: &str) -> (Recipe, Image) {
    let (recipe, image_str) = input.split_once("\n\n").unwrap();
    let bytes = recipe.as_bytes();
    let recipe = std::array::from_fn(|i| {
       bytes[i * RECIPE_CHUNK_SIZE..(i + 1) * RECIPE_CHUNK_SIZE]
           .iter()
           .fold(0u64, |acc, &b| (acc << 1) | (u64::from(b == b'#')))
    });

    let image: Image = image_str.lines().enumerate()
        .flat_map(|(y, line)|
            line.as_bytes().iter().enumerate()
                .filter(|&(_, &v)| v == b'#')
                .map(move |(x, _)| (y as i32, x as i32))
        ).collect();

    (recipe, image)
}

fn step(image: &Image, recipe: &Recipe) -> Image {
    let mut result = Image::new();
    let mut solved_mask = Image::new();

    for (cy, cx) in image {
        for y in (cy-1)..=(cy+1) {
            for x in (cx-1)..=(cx+1) {
                if solved_mask.contains(&(y, x)) { continue; }

                let index =
                    (usize::from(image.contains(&(y - 1, x - 1))) << 8) |
                    (usize::from(image.contains(&(y - 1, x + 0))) << 7) |
                    (usize::from(image.contains(&(y - 1, x + 1))) << 6) |
                    (usize::from(image.contains(&(y + 0, x - 1))) << 5) |
                    (usize::from(image.contains(&(y + 0, x + 0))) << 4) |
                    (usize::from(image.contains(&(y + 0, x + 1))) << 3) |
                    (usize::from(image.contains(&(y + 1, x - 1))) << 2) |
                    (usize::from(image.contains(&(y + 1, x + 0))) << 1) |
                    (usize::from(image.contains(&(y + 1, x + 1))) << 0);

                //println!("Index {}\trecipe[{}] & ({})", index, index / RECIPE_CHUNK_SIZE, 1u64 << (index as u64 & 0x3F));
                if (recipe[index / RECIPE_CHUNK_SIZE] & (1u64 << (63 - (index as u64 & 0x3F)))) > 0 {
                    result.insert((y, x));
                }
                solved_mask.insert((y, x));
            }
        }
    }

    result
}

fn print_image(img: &Image) {
    let Some(min_y) = img.iter().map(|p| p.0).min() else {
        println!("#");
        return;
    };
    let max_y = img.iter().map(|p| p.0).max().unwrap();
    let min_x = img.iter().map(|p| p.1).min().unwrap();
    let max_x = img.iter().map(|p| p.1).max().unwrap();

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            print!("{}", if img.contains(&(y, x)) { '#' } else { '.' });
        }
        println!();
    }
}

#[cfg(test)]
mod test {
    use crate::{parse, print_image, step};

    #[test]
    fn test_parse() {
        let input = include_str!("../input-sample.txt");
        let (recipe, image) = parse(input);
        //                      ..#.#..#####.#.#.#.###.##.....###.##.#..###.####..#####..#....#.
        assert_eq!(recipe[0], 0b0010100111110101010111011000001110110100111011110011111001000010);
        //                      .#..##..###..######.###...####..#..#####..##..#.#####...##.#.#..
        assert_eq!(recipe[1], 0b0100110011100111111011100011110010011111001100101111100011010100);
        //                      #.##..#.#......#.###.######.###.####...#.##.##..#..#..#####.....
        assert_eq!(recipe[2], 0b1011001010000001011101111110111011110001011011001001001111100000);
        //                      #.#....###..#.##......#.....#..#..#..##..#...##.######.####.####
        assert_eq!(recipe[3], 0b1010000111001011000000100000100100100110010001101111110111101111);
        //                      .#.#...#.......#..#.#.#...####.##.#......#..#...##.#.##..#...##.
        assert_eq!(recipe[4], 0b0101000100000001001010100011110110100000010010001101011001000110);
        //                      #.##..###.#......#.#.......#.#.#.####.###.##...#.....####.#..#..
        assert_eq!(recipe[5], 0b1011001110100000010100000001010101111011101100010000011110100100);
        //                      #.##.#....##..#.####....##...##..#...#......#.#.......#.......##
        assert_eq!(recipe[6], 0b1011010000110010111100001100011001000100000010100000001000000011);
        //                      ..####..#...#.#.#...##..#.#..###..#####........#..####......#..#
        assert_eq!(recipe[7], 0b0011110010001010100011001010011100111110000000010011110000001001);

        assert!(image.contains(&(0, 0)));
        assert!(!image.contains(&(0, 1)));
        assert!(image.contains(&(4, 4)));
    }

    #[test]
    fn test_step() {
        let (recipe, image) = parse(include_str!("../input-sample.txt"));
        //print_image(&image); println!();

        let image = step(&image, &recipe);
        //print_image(&image); println!();

        let image = step(&image, &recipe);
        print_image(&image); println!();

        assert_eq!(image.len(), 35);
    }
}
