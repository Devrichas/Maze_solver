use knossos::maze::*;

fn maze(x: usize, y: usize) {
    let grid = OrthogonalMazeBuilder::new()
        .height(x)
        .width(y)
        .algorithm(Box::new(GrowingTree::new(Method::Random)))
        .build();
    let map = grid.format(GameMap::new().span(1).with_start_goal()).into_inner();
    println!("{}", map);
}

fn main() {
    maze(5, 5);
}
