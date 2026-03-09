const ROBLOX_OPEN_TAG: &str = "<roblox";
const ROBLOX_CLOSE_TAG: &str = "</roblox>";

fn trim_to_roblox_document(input: &str) -> &str {
    let input = input
        .trim_start_matches('\u{feff}')
        .trim_start_matches('\0');

    match input.find(ROBLOX_OPEN_TAG) {
        Some(start) => {
            let document = &input[start..];

            match document.rfind(ROBLOX_CLOSE_TAG) {
                Some(end) => &document[..end + ROBLOX_CLOSE_TAG.len()],
                None => document,
            }
        }
        None => input,
    }
}

pub fn strip_unknown_xml_tags(input: &str, unknown_tags: &[&str]) -> String {
    let mut text = input.to_owned();

    for tag in unknown_tags {
        let open = format!("<{}", tag);

        loop {
            let start = match text.find(&open) {
                Some(index) => index,
                None => break,
            };

            let gt_offset = match text[start..].find('>') {
                Some(index) => index,
                None => break,
            };
            let gt = start + gt_offset + 1;

            let is_self_closing = text[start..gt].trim_end().ends_with("/>");
            if is_self_closing {
                text.replace_range(start..gt, "");
                continue;
            }

            let close_tag = format!("</{}>", tag);
            let close_offset = match text[gt..].find(&close_tag) {
                Some(index) => index,
                None => break,
            };

            let end = gt + close_offset + close_tag.len();
            text.replace_range(start..end, "");
        }
    }

    text
}

pub fn prepare_xml_for_decode(input: &str, unknown_tags: &[&str]) -> String {
    strip_unknown_xml_tags(trim_to_roblox_document(input), unknown_tags)
}
