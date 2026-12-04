pub fn char_at(cur_string: &String, idx: usize) -> char {
    cur_string.chars().nth(idx).unwrap()
}
