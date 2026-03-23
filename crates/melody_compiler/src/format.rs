pub fn format(source: &str) -> String {
    format_line_comments(source)
}

fn format_line_comments(source: &str) -> String {
    source
        .lines()
        .map(|line| {
            if line.trim_start().starts_with("//") {
                line.to_owned()
            } else {
                let comment = line.trim_start().trim_start_matches("//");
                format!("/*{comment}*/")
            }
        })
        .collect::<Vec<String>>()
        .join("\n")
}
