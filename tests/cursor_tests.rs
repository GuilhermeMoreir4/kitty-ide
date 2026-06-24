use kitty::editor::Cursor;

fn line_len(lens: &[usize]) -> impl Fn(usize) -> usize + '_ {
    |row| lens.get(row).copied().unwrap_or(0)
}

#[test]
fn test_initial_position() {
    let c = Cursor::new();
    assert_eq!(c.row, 0);
    assert_eq!(c.col, 0);
}

#[test]
fn test_move_up_clamps_at_zero() {
    let mut c = Cursor::new();
    c.move_up(1, line_len(&[5]));
    assert_eq!(c.row, 0);
}

#[test]
fn test_move_down_clamps_at_last_line() {
    let mut c = Cursor::new();
    c.move_down(1, line_len(&[5]));
    assert_eq!(c.row, 0);

    c.move_down(2, line_len(&[5, 3]));
    assert_eq!(c.row, 1);
    c.move_down(2, line_len(&[5, 3]));
    assert_eq!(c.row, 1);
}

#[test]
fn test_col_clamp_after_move_up() {
    let mut c = Cursor::new();
    c.row = 1;
    c.col = 10;
    c.move_up(2, line_len(&[3, 10]));
    assert_eq!(c.row, 0);
    assert_eq!(c.col, 3);
}

#[test]
fn test_wrap_left_to_previous_line() {
    let mut c = Cursor::new();
    c.row = 1;
    c.col = 0;
    c.move_left(line_len(&[4, 0]));
    assert_eq!(c.row, 0);
    assert_eq!(c.col, 4);
}

#[test]
fn test_wrap_right_to_next_line() {
    let mut c = Cursor::new();
    c.row = 0;
    c.col = 3;
    c.move_right(2, line_len(&[3, 5]));
    assert_eq!(c.row, 1);
    assert_eq!(c.col, 0);
}

#[test]
fn test_no_wrap_right_on_last_line() {
    let mut c = Cursor::new();
    c.col = 5;
    c.move_right(1, line_len(&[5]));
    assert_eq!(c.row, 0);
    assert_eq!(c.col, 5);
}
