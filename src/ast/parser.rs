use super::model::{ByteSpan, ComponentNode, PropertyBinding, SlintDocument};
pub fn parse_document(source: &str) -> SlintDocument {
    let mut next_id = 1usize;
    let root = parse_first_component(source, &mut next_id);
    SlintDocument {
        source: source.to_string(),
        root,
    }
}
fn parse_first_component(src: &str, next_id: &mut usize) -> Option<ComponentNode> {
    let comp_idx = src.find("export component ").map(|p| p + "export ".len()).or_else(|| src.find("component "))?;
    let brace_open = src[comp_idx..].find('{')? + comp_idx;
    let header = src[comp_idx..brace_open].trim();
    let element_id = header.split_whitespace().nth(1).map(|s| s.to_string());
    let element_type = header
        .split("inherits")
        .nth(1)
        .and_then(|s| s.split_whitespace().next())
        .unwrap_or("Window")
        .to_string();
    let brace_close = find_matching_brace(src, brace_open)?;
    let mut node = parse_block(
        src,
        element_id,
        element_type,
        comp_idx,
        brace_open,
        brace_close,
        next_id,
    );
    node.span = ByteSpan {
        start: comp_idx,
        end: brace_close + 1,
    };
    Some(node)
}
fn parse_block(
    src: &str,
    element_id: Option<String>,
    element_type: String,
    start: usize,
    brace_open: usize,
    brace_close: usize,
    next_id: &mut usize,
) -> ComponentNode {
    let node_id = *next_id;
    *next_id += 1;
    let mut properties = Vec::new();
    let mut children = Vec::new();
    let mut i = brace_open + 1;
    while i < brace_close {
        i = skip_ws_and_comments(src, i, brace_close);
        if i >= brace_close {
            break;
        }
        if src[i..brace_close].starts_with("states") || src[i..brace_close].starts_with("transitions") {
            if let Some(bracket_rel) = src[i..brace_close].find('[') {
                let between = src[i..i + bracket_rel].trim();
                if between == "states" || between == "transitions" {
                    if let Some(bracket_close) = find_matching_bracket(src, i + bracket_rel) {
                        i = bracket_close + 1;
                        continue;
                    }
                }
            }
        }
        if let Some((kind, delim_pos)) = next_statement_delimiter(src, i, brace_close) {
            match kind {
                Delimiter::Semicolon => {
                    let stmt = src[i..delim_pos].trim();
                    if let Some(colon_pos) = stmt.find(':') {
                        let name = stmt[..colon_pos].trim().to_string();
                        let value = stmt[colon_pos + 1..].trim().to_string();
                        if !name.is_empty()
                            && !name.starts_with("in ")
                            && !name.starts_with("out ")
                            && !name.starts_with("in-out ")
                            && !name.starts_with("callback ")
                        {
                            properties.push(PropertyBinding {
                                name,
                                value,
                                span: ByteSpan {
                                    start: i,
                                    end: delim_pos + 1,
                                },
                            });
                        }
                    }
                    i = delim_pos + 1;
                }
                Delimiter::OpenBrace => {
                    if let Some(child_close) = find_matching_brace(src, delim_pos) {
                        let header = src[i..delim_pos].trim();
                        if let Some((cid, ctype)) = parse_element_header(header) {
                            let child = parse_block(
                                src,
                                cid,
                                ctype,
                                i,
                                delim_pos,
                                child_close,
                                next_id,
                            );
                            children.push(child);
                        }
                        i = child_close + 1;
                    } else {
                        break;
                    }
                }
            }
        } else {
            break;
        }
    }
    ComponentNode {
        node_id,
        element_id,
        element_type,
        properties,
        children,
        span: ByteSpan {
            start,
            end: brace_close + 1,
        },
        body_start: brace_open + 1,
        body_end: brace_close,
    }
}
fn parse_element_header(header: &str) -> Option<(Option<String>, String)> {
    let trimmed = header.trim();
    if trimmed.is_empty()
        || trimmed.contains("=>")
        || trimmed.starts_with("states")
        || trimmed.starts_with("transitions")
        || trimmed.starts_with("animate")
        || trimmed.starts_with("for ")
        || trimmed.starts_with("if ")
        || trimmed.starts_with("changed ")
        || trimmed.starts_with("property ")
        || trimmed.starts_with("in ")
        || trimmed.starts_with("out ")
        || trimmed.starts_with("in-out ")
        || trimmed.starts_with("private ")
        || trimmed.starts_with("public ")
    {
        return None;
    }
    if let Some(assign_pos) = trimmed.find(":=") {
        let id = trimmed[..assign_pos].trim().to_string();
        let ty = trimmed[assign_pos + 2..].trim().to_string();
        Some((Some(id), ty))
    } else {
        let ty = trimmed.split_whitespace().next()?.to_string();
        Some((None, ty))
    }
}
enum Delimiter {
    Semicolon,
    OpenBrace,
}
fn next_statement_delimiter(src: &str, start: usize, limit: usize) -> Option<(Delimiter, usize)> {
    let bytes = src.as_bytes();
    let mut i = start;
    let mut in_string = false;
    while i < limit {
        let b = bytes[i];
        if b == b'"' && (i == 0 || bytes[i - 1] != b'\\') {
            in_string = !in_string;
        } else if !in_string {
            if b == b';' {
                return Some((Delimiter::Semicolon, i));
            }
            if b == b'{' {
                return Some((Delimiter::OpenBrace, i));
            }
        }
        i += 1;
    }
    None
}
fn find_matching_brace(src: &str, open_pos: usize) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut depth = 0usize;
    let mut in_string = false;
    let mut i = open_pos;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' && (i == 0 || bytes[i - 1] != b'\\') {
            in_string = !in_string;
        } else if !in_string {
            if b == b'{' {
                depth += 1;
            } else if b == b'}' {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
        }
        i += 1;
    }
    None
}
fn find_matching_bracket(src: &str, open_pos: usize) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut depth = 0usize;
    let mut in_string = false;
    let mut i = open_pos;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' && (i == 0 || bytes[i - 1] != b'\\') {
            in_string = !in_string;
        } else if !in_string {
            if b == b'[' {
                depth += 1;
            } else if b == b']' {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
        }
        i += 1;
    }
    None
}
fn skip_ws_and_comments(src: &str, mut i: usize, limit: usize) -> usize {
    let bytes = src.as_bytes();
    while i < limit {
        if bytes[i].is_ascii_whitespace() {
            i += 1;
        } else if i + 1 < limit && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            while i < limit && bytes[i] != b'\n' {
                i += 1;
            }
        } else {
            break;
        }
    }
    i
}
