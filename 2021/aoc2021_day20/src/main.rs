const RECIPE_CHUNK_SIZE: usize = 64;
type Recipe = [u64; 8];
type Point = (i32, i32);
struct Image {
    pixels: Vec<Vec<bool>>,
    infinite_pixels_lit: bool
}

impl Image {
    fn count_lit_pixels(&self) -> (usize, bool) {
        (self.pixels.iter().map(|r| r.iter().filter(|&v| *v).count()).sum(), self.infinite_pixels_lit)
    }

    fn dimensions(&self) -> ((i32, i32), (i32, i32)) {
        ((0, self.pixels.len() as i32 - 1), (0, self.pixels.len() as i32 - 1))
    }

    fn is_pixel_lit(&self, &(y, x): &Point) -> bool {
        if y < 0 || y >= self.pixels.len() as i32 || x < 0 || x >= self.pixels[y as usize].len() as i32 {
            self.infinite_pixels_lit
        } else {
            self.pixels[y as usize][x as usize]
        }
    }
}

impl FromIterator<Point> for Image {
    fn from_iter<T: IntoIterator<Item=Point>>(iter: T) -> Self {
        let all_points: Vec<Point> = iter.into_iter().collect();
        let Some(min_x) = all_points.iter().map(|(_, x)| x).min() else {
            return Image {
                pixels: vec![vec![false]],
                infinite_pixels_lit: false
            };
        };
        let max_x = all_points.iter().map(|(_, x)| x).max().unwrap();
        let min_y = all_points.iter().map(|(y, _)| y).min().unwrap();
        let max_y = all_points.iter().map(|(y, _)| y).max().unwrap();

        let mut pixels: Vec<Vec<bool>> = Vec::new();
        for _ in *min_y..=*max_y {
            let mut row = Vec::new();
            for _ in *min_x..=*max_x {
                row.push(false);
            }
            pixels.push(row);
        }

        for (y, x) in all_points.iter() {
            pixels[(y - min_y) as usize][(x - min_x) as usize] = true;
        }

        Image {
            pixels,
            infinite_pixels_lit: false
        }
    }
}

fn main() {
    let (recipe, image ) = parse(include_str!("../input.txt"));
    let mut image = image;
    for _ in 0..2 {
        image = step(&image, &recipe);
    }

    println!("Part 1: {}", image.count_lit_pixels().0);

    for _ in 2..50 {
        image = step(&image, &recipe);
    }

    println!("Part 2: {}", image.count_lit_pixels().0);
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
    let ((min_y, max_y), (min_x, max_x)) = image.dimensions();

    let pixels: Vec<Vec<bool>> =
        ((min_y-1)..=(max_y+1)).map(|y|
            ((min_x-1)..=(max_x+1)).map(|x| {
                let index = (usize::from(image.is_pixel_lit(&(y - 1, x - 1))) << 8) |
                    (usize::from(image.is_pixel_lit(&(y - 1, x + 0))) << 7) |
                    (usize::from(image.is_pixel_lit(&(y - 1, x + 1))) << 6) |
                    (usize::from(image.is_pixel_lit(&(y + 0, x - 1))) << 5) |
                    (usize::from(image.is_pixel_lit(&(y + 0, x + 0))) << 4) |
                    (usize::from(image.is_pixel_lit(&(y + 0, x + 1))) << 3) |
                    (usize::from(image.is_pixel_lit(&(y + 1, x - 1))) << 2) |
                    (usize::from(image.is_pixel_lit(&(y + 1, x + 0))) << 1) |
                    (usize::from(image.is_pixel_lit(&(y + 1, x + 1))) << 0);

                (recipe[index / RECIPE_CHUNK_SIZE] & (1u64 << (63 - (index as u64 & 0x3F)))) > 0
            }).collect()
        ).collect();

    Image {
        pixels,
        infinite_pixels_lit: if image.infinite_pixels_lit {
            (recipe.last().unwrap() & 1) == 1
        } else {
            (recipe[0] >> (RECIPE_CHUNK_SIZE - 1)) == 1
        }
    }
}

fn print_image(img: &Image) {
    let ((min_y, max_y), (min_x, max_x)) = img.dimensions();

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            print!("{}", if img.is_pixel_lit(&(y, x)) { '#' } else { '.' });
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

        assert!(image.is_pixel_lit(&(0, 0)));
        assert!(!image.is_pixel_lit(&(0, 1)));
        assert!(image.is_pixel_lit(&(4, 4)));
    }

    #[test]
    fn test_step() {
        let (recipe, image) = parse(include_str!("../input-sample.txt"));
        //print_image(&image); println!();

        let image = step(&image, &recipe);
        //print_image(&image); println!();

        let image = step(&image, &recipe);
        print_image(&image); println!();

        let (finite, _infinite) = image.count_lit_pixels();
        assert_eq!(finite, 35);

        let mut image = image;
        for _ in 2..50 {
            image = step(&image, &recipe);
        }
        let (finite, _infinite) = image.count_lit_pixels();
        assert_eq!(finite, 3351);
    }
}
