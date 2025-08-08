pub fn build_proverb(list: &[&str]) -> String {
    if list.is_empty() {
        return String::new();
    }
    let mut result = Vec::new();
    for window in list.windows(2) {
        result.push(format!(
            "For want of a {} the {} was lost.",
            window[0], window[1]
        ))
    }
    if !list.is_empty() {
        result.push(format!("And all for the want of a {}.", list[0]));
    }
    result.join("\n")
}

//is_empty() checks the values in the list
//for in loop
//.windows(2) gives [["nail", "shoe"], ["shoe", "horse"]].
