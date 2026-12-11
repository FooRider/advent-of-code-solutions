#[derive(PartialEq, Clone, Debug)]
pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<T>
}

impl<T> Grid<T> {
    pub fn get(&self, x: usize, y: usize) -> &T { &self.cells[y * self.width + x] }
    pub fn set(&mut self, x: usize, y: usize, value: T) { self.cells[y * self.width + x] = value; }
}

impl<T: Copy> Grid<T> {
    pub fn build(width: usize, height: usize, data: &[T]) -> Grid<T> {
        let cells: Vec<T> = data.iter().map(|i| *i).collect();
        Grid {
            width,
            height,
            cells
        }
    }
}