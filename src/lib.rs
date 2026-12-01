pub fn adjacent_8(x: i32, y: i32) -> [(i32, i32); 8] {
    let mut out = [(0, 0); 8];
    let mut i = 0;
    for y_d in -1..=1 {
        for x_d in -1..=1 {
            if x_d == 0 && y_d == 0 {
                continue;
            }
            out[i] = (x + x_d, y + y_d);
            i += 1;
        }
    }
    out
}
