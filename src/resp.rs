pub fn parse_resp(input: &[u8]) -> Option<Vec<String>> {
    // Example, client send: *2\r\n$4\r\nECHO\r\n$5\r\nhello\r\n
    let input = std::str::from_utf8(input).ok()?;
    let mut lines = input.split("\r\n").filter(|l| !l.is_empty());

    let first = lines.next()?;
    if !first.starts_with('*') {
        // Not an array
        return None;
    }

    let num_elements: usize = first[1..].parse().ok()?;
    let mut result = Vec::with_capacity(num_elements);

    while let Some(line) = lines.next() {
        if line.starts_with("$") {
            let len: usize = line[1..].parse().ok()?;
            if let Some(data) = lines.next() {
                if data.len() == len {
                    result.push(data.to_string());
                } else {
                    return None; // Length mismatch
                }
            }
        }
    }
    if result.len() == num_elements {
        Some(result)
    } else {
        None
    }
}
