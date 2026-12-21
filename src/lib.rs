//! Arrange the Reminders panel: where the new reminder form, the test strip and the list sit, the form's fields and labels, headings in the list, what each reminder shows after its title, and how Create, Delete and Save changes look.
//! Tenko draws every reminder from its own records, checks what you enter, and creates, saves, sends or deletes only after your click. Changing the layout never changes a reminder, and what you have typed stays.
use tenko_layout_sdk::bindings;

fn tools(layout: &str) -> &'static [&'static str] {
    match layout {
        "queue" => &["pending", "scheduled", "updated"],
        "review" => &["updated", "title", "scheduled"],
        "titles" => &["title", "pending", "scheduled"],
        _ => &["scheduled", "pending", "title", "updated"],
    }
}

// The Reminders panel. Tenko fills the form and every reminder from its own records and controls,
// checks each entry and runs each button.
struct View {
    // Top to bottom: "compose" (the new reminder form), "test" (Send a test reminder now) and "list"
    // (your reminders), each once. The form and the list always stay. Leave out "test" to hide the strip.
    sections: &'static [&'static str],
    // The form's fields in order, each with its label: "title", "when", "details" and "destinations",
    // each once. Title, When and Destinations always stay. Leave out "details" and a new reminder has none.
    form: &'static [(&'static str, &'static str)],
    // Create reminder: (caption, icon). Empty values keep Tenko's button. A caption makes it an icon
    // button: "plus" or "check-circle".
    create: (&'static str, &'static str),
    // Headings in the list, outermost first: "state" (Scheduled, Sending, Sent, Cancelled), "day" (the day
    // a reminder is due) or "linked" (the task or event it belongs to). At most two, each once.
    // The shortcuts order the reminders under each heading.
    groups: &'static [&'static str],
    // What each reminder shows after its title, in order: "when" (date and time), "details",
    // "destinations", "status" (its state and time) and "linked" (its task or event), each at most once.
    // A caption (up to 36 characters, starting with a letter or digit) labels its field. Status and
    // linked share a line when they sit side by side, and their caption shows when you point at them.
    // A part left out is not drawn, and Save changes keeps its saved value.
    columns: &'static [(&'static str, &'static str)],
    // Delete and Save changes on each reminder: (caption, icon). Empty values keep Tenko's buttons. A
    // caption makes it an icon button: "trash" or "close" for Delete, "check-circle" for Save changes.
    // Delete always stays left of Save changes, which shows only while a reminder can still change.
    delete: (&'static str, &'static str),
    save: (&'static str, &'static str),
}

// Tenko's own panel: the form, the test strip and the list in time order, each reminder with its date
// and time, details, destinations and status line.
const TIMELINE: View = View {
    sections: &["compose", "test", "list"],
    form: &[("title", "Title"), ("when", "When"), ("details", "Details"), ("destinations", "Destinations")],
    create: ("", ""),
    groups: &[],
    columns: &[("when", "When"), ("details", "Details"), ("destinations", "Destinations"), ("status", "Status"), ("linked", "Linked to")],
    delete: ("", ""),
    save: ("", ""),
};

// Reminders under their status, then the day they are due. The status line leaves out the state and
// time, so only a linked reminder has one, with its task or event. The list follows the form and the
// test strip moves to the bottom.
const QUEUE: View = View {
    sections: &["compose", "list", "test"],
    form: &[("title", "Title"), ("when", "When"), ("details", "Details"), ("destinations", "Destinations")],
    create: ("", ""),
    groups: &["state", "day"],
    columns: &[("when", "When"), ("destinations", "Send to"), ("details", "Details"), ("linked", "Linked to")],
    delete: ("", ""),
    save: ("", ""),
};

// The list above the form, each reminder's status line right after its title, without the test strip.
// Delete and Save changes are icon buttons.
const REVIEW: View = View {
    sections: &["list", "compose"],
    form: &[("title", "Title"), ("when", "When"), ("details", "Details"), ("destinations", "Destinations")],
    create: ("", ""),
    groups: &[],
    columns: &[("status", "Status"), ("linked", "Linked to"), ("when", "When"), ("details", "Details"), ("destinations", "Destinations")],
    delete: ("Delete reminder", "trash"),
    save: ("Save changes", "check-circle"),
};

// Each reminder's details right after its title, and a form that asks for the details before the time.
const TITLES: View = View {
    sections: &["compose", "test", "list"],
    form: &[("title", "Title"), ("details", "Details"), ("when", "When"), ("destinations", "Destinations")],
    create: ("", ""),
    groups: &[],
    columns: &[("details", "Details"), ("when", "When"), ("destinations", "Destinations"), ("status", "Status"), ("linked", "Linked to")],
    delete: ("", ""),
    save: ("", ""),
};

fn view(layout: &str) -> &'static View {
    match layout {
        "queue" => &QUEUE,
        "review" => &REVIEW,
        "titles" => &TITLES,
        _ => &TIMELINE,
    }
}

// True when a name appears twice.
fn repeated(names: &[&str]) -> bool {
    names.iter().enumerate().any(|(at, name)| names[..at].contains(name))
}

// Declare the panel after the shortcuts: what each reminder shows, then the form, the test strip and
// the list in their order. No reminder, title, time or destination is sent.
fn declare(nodes: &mut Vec<String>, view: &View) -> Result<(), String> {
    // A misspelt, repeated or missing name fails the render, so the panel never changes without notice.
    if repeated(view.sections) || view.sections.iter().any(|section| !["compose", "test", "list"].contains(section))
        || !view.sections.contains(&"compose") || !view.sections.contains(&"list") {
        return Err("Unknown, repeated or missing reminders section".into());
    }
    let form: Vec<&str> = view.form.iter().map(|field| field.0).collect();
    if repeated(&form) || form.iter().any(|field| !["title", "when", "details", "destinations"].contains(field))
        || ["title", "when", "destinations"].iter().any(|field| !form.contains(field)) {
        return Err("Unknown, repeated or missing form field".into());
    }
    if view.groups.len() > 2 || repeated(view.groups) || view.groups.iter().any(|key| !["state", "day", "linked"].contains(key)) {
        return Err("Unknown or repeated reminder heading".into());
    }
    let fields: Vec<&str> = view.columns.iter().map(|column| column.0).collect();
    if repeated(&fields) || fields.iter().any(|field| !["when", "details", "destinations", "status", "linked"].contains(field)) {
        return Err("Unknown or repeated reminder detail".into());
    }
    // Each button's icon must be one Tenko allows for it, and an icon needs a caption.
    let looks: [((&str, &str), &[&str]); 3] = [
        (view.create, &["plus", "check-circle"]),
        (view.delete, &["trash", "close"]),
        (view.save, &["check-circle"]),
    ];
    if looks.iter().any(|&((caption, icon), icons)| !icon.is_empty() && (caption.is_empty() || !icons.contains(&icon))) {
        return Err("Unknown button icon, or an icon without a caption".into());
    }
    node(nodes, "view", "column", None, "{}");
    node(nodes, "columns", "row", Some("view"), "{}");
    for &(field, caption) in view.columns {
        node(nodes, &format!("columns.{field}"), "text", Some("columns"), &label(caption));
    }
    for &section in view.sections {
        match section {
            // The form: each field's label in order, then Create reminder.
            "compose" => {
                node(nodes, "compose", "column", Some("view"), "{}");
                for &(field, caption) in view.form {
                    node(nodes, &format!("compose.{field}"), "text", Some("compose"), &label(caption));
                }
                node(nodes, "compose.actions", "actions", Some("compose"), "{}");
                node(nodes, "compose.create", "button", Some("compose.actions"), &slot("create", "affirmative", view.create));
            }
            // Send a test reminder now: one strip Tenko draws.
            "test" => node(nodes, "test", "row", Some("view"), "{}"),
            _ => {
                node(nodes, "list", "column", Some("view"), "{}");
                for &key in view.groups {
                    node(nodes, &format!("list.by-{key}"), "row", Some("list"), "{}");
                }
                // The reminder stays the last child. Delete and Save changes reach one reminder, never a heading.
                node(nodes, "list.row", "row", Some("list"), "{}");
                node(nodes, "list.row.actions", "actions", Some("list.row"), "{}");
                node(nodes, "list.row.delete", "button", Some("list.row.actions"), &slot("delete", "negative", view.delete));
                node(nodes, "list.row.save", "button", Some("list.row.actions"), &slot("save", "affirmative", view.save));
            }
        }
    }
    Ok(())
}

struct Panel;

impl bindings::exports::nucleus::public_widget::widget::Guest for Panel {
    fn init(version: String) -> Result<(), String> {
        if version == "1.0.0" { Ok(()) } else { Err("Unsupported widget interface".into()) }
    }

    fn render(_id: String, props: String) -> Result<String, String> {
        // The shortcut row, unchanged for every layout and every desktop.
        let shortcuts = tenko_layout_sdk::render(&props, tools)?;
        let version = |key: &str| member(&props, key).and_then(|value| value.parse::<u64>().ok());
        // Older desktops get the original buttons, and so does a desktop that does not ask for a panel.
        if version("panelToolbarVersion") != Some(1) || !version("panelViewVersion").is_some_and(|number| number >= 1) {
            return Ok(shortcuts);
        }
        let layout = member(&props, "settings").and_then(|settings| member(settings, "layout")).unwrap_or_default();
        let mut nodes = Vec::new();
        declare(&mut nodes, view(layout.trim_matches('"')))?;
        append(shortcuts, &nodes)
    }

    fn on_event(_id: String, _event: String) -> Result<Option<String>, String> { Ok(None) }
}

bindings::export!(Panel with_types_in bindings);

// -------------------------------------------------------------------------------------------------
// JSON text. The package has no JSON library: it reads the three values it needs from Tenko's render
// input and adds its declaration to the shortcut reply as text. No need to edit below.

// A string as JSON.
fn quoted(text: &str) -> String {
    let mut json = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => json.push_str("\\\""),
            '\\' => json.push_str("\\\\"),
            c if (c as u32) < 0x20 => json.push_str(&format!("\\u{:04x}", c as u32)),
            c => json.push(c),
        }
    }
    json.push('"');
    json
}

// One node of the declaration.
fn node(nodes: &mut Vec<String>, id: &str, kind: &str, parent: Option<&str>, props: &str) {
    let parent = parent.map_or_else(|| "null".to_string(), quoted);
    nodes.push(format!("{{\"id\":{},\"kind\":\"{kind}\",\"parent\":{parent},\"props\":{props}}}", quoted(id)));
}

// A label's props.
fn label(caption: &str) -> String {
    format!("{{\"text\":{}}}", quoted(caption))
}

// A button's props. Empty values keep Tenko's; a caption makes it an icon button.
fn slot(action: &str, decision: &str, (caption, icon): (&str, &str)) -> String {
    if caption.is_empty() {
        return format!("{{\"action\":\"{action}\",\"label\":\"{action}\",\"decision\":\"{decision}\"}}");
    }
    let glyph = if icon.is_empty() { String::new() } else { format!(",\"icon\":{}", quoted(icon)) };
    format!("{{\"action\":\"{action}\",\"label\":{},\"decision\":\"{decision}\",\"iconOnly\":true{glyph}}}", quoted(caption))
}

// The shortcut reply with the declaration after its last node.
fn append(reply: String, nodes: &[String]) -> Result<String, String> {
    let end = reply.rfind(']').ok_or("Invalid shortcut reply")?;
    Ok(format!("{},{}{}", &reply[..end], nodes.join(","), &reply[end..]))
}

// The raw value of `key` among the outermost members of the JSON object `json`, such as `1` or
// `"queue"`. Strings and nested values are skipped whole.
fn member<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let mut at = json.find('{')? + 1;
    loop {
        let name = at + json.get(at..)?.find('"')?;
        let after = skip(json, name);
        let colon = after + json.get(after..)?.find(':')?;
        let value = json.get(colon + 1..)?;
        let start = colon + 1 + value.len() - value.trim_start().len();
        let end = skip(json, start);
        if json.get(name + 1..after.checked_sub(1)?)? == key {
            return json.get(start..end).map(str::trim_end);
        }
        // A comma leads to the next member. Anything else closes the object.
        let rest = json.get(end..)?.trim_start();
        if !rest.starts_with(',') {
            return None;
        }
        at = json.len() - rest.len() + 1;
    }
}

// Where the JSON value that starts at `at` ends: after a string, object or array, or at the comma or
// bracket after a number or word.
fn skip(json: &str, mut at: usize) -> usize {
    let bytes = json.as_bytes();
    let (mut depth, mut inside) = (0u32, false);
    while let Some(&byte) = bytes.get(at) {
        at += 1;
        if inside {
            if byte == b'\\' {
                at += 1;
            } else if byte == b'"' {
                inside = false;
                if depth == 0 {
                    return at;
                }
            }
            continue;
        }
        match byte {
            b'"' => inside = true,
            b'{' | b'[' => depth += 1,
            b',' | b'}' | b']' if depth == 0 => return at - 1,
            b'}' | b']' => {
                depth -= 1;
                if depth == 0 {
                    return at;
                }
            }
            _ => {}
        }
    }
    bytes.len()
}
