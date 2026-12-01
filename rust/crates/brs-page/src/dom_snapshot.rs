//! VOM / `DOMSnapshot.captureSnapshot` decoder & renderer (`BASIC_SNAPSHOT` 16 styles, closed Shadow DOM, OOPIF).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use anyhow::Result;
use serde_json::Value;

use crate::page::TabPage;
use crate::snapshot::{self, MAX_FRAMES, RenderedEntry};
use crate::state::PageTab;

/// Minimal computed-style set (16 styles from `Tencent/BrowserSkill` `BASIC_SNAPSHOT`).
pub const BASIC_COMPUTED_STYLES: &[&str] = &[
    "position",
    "pointer-events",
    "cursor",
    "visibility",
    "opacity",
    "font-size",
    "color",
    "background-color",
    "background-image",
    "background-clip",
    "-webkit-background-clip",
    "overflow-x",
    "overflow-y",
    "width",
    "height",
    "z-index",
];

const NON_TEXT_TAGS: &[&str] = &["style", "script", "noscript", "template"];

#[derive(Debug, Clone)]
pub struct DomSnapshotRenderOpts {
    pub only_within_viewport: bool,
    pub interactive_only: bool,
    pub compact: bool,
    pub max_items: usize,
}

impl Default for DomSnapshotRenderOpts {
    fn default() -> Self {
        Self { only_within_viewport: false, interactive_only: false, compact: true, max_items: 200 }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomSnapshotRef {
    pub ref_id: String,
    pub frame_id: String,
    pub backend_node_id: i64,
    pub role: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct DomSnapshotOutput {
    pub entries: Vec<RenderedEntry>,
    pub refs: Vec<DomSnapshotRef>,
    pub closed_shadow_nodes: usize,
    pub frames_captured: usize,
}

struct ParsedDoc {
    frame_id: String,
    url: String,
    node_count: usize,
    parent_index: Vec<i64>,
    node_name: Vec<String>,
    node_type: Vec<i64>,
    backend_node_id: Vec<i64>,
    attrs: Vec<HashMap<String, String>>,
    node_value: Vec<String>,
    children: Vec<Vec<usize>>,
    content_docs: HashMap<usize, usize>,
    shadow_types: HashMap<usize, String>,
    input_values: HashMap<usize, String>,
    text_values: HashMap<usize, String>,
    checked: HashSet<usize>,
    selected: HashSet<usize>,
    clickable: HashSet<usize>,
    bounds: HashMap<usize, [f64; 4]>,
    visibility: HashMap<usize, String>,
    opacity: HashMap<usize, String>,
}

fn str_at(strings: &[String], idx: i64) -> String {
    if idx < 0 {
        return String::new();
    }
    strings.get(idx as usize).cloned().unwrap_or_default()
}

fn sparse_str_map(sparse: Option<&Value>, strings: &[String]) -> HashMap<usize, String> {
    let mut out = HashMap::new();
    let Some(obj) = sparse.and_then(Value::as_object) else { return out };
    let (Some(idxs), Some(vals)) = (obj.get("index").and_then(Value::as_array), obj.get("value").and_then(Value::as_array)) else {
        return out;
    };
    for (i, v) in idxs.iter().zip(vals.iter()) {
        if let (Some(ni), Some(si)) = (i.as_u64(), v.as_i64()) {
            out.insert(ni as usize, str_at(strings, si));
        }
    }
    out
}

fn sparse_usize_map(sparse: Option<&Value>) -> HashMap<usize, usize> {
    let mut out = HashMap::new();
    let Some(obj) = sparse.and_then(Value::as_object) else { return out };
    let (Some(idxs), Some(vals)) = (obj.get("index").and_then(Value::as_array), obj.get("value").and_then(Value::as_array)) else {
        return out;
    };
    for (i, v) in idxs.iter().zip(vals.iter()) {
        if let (Some(ni), Some(di)) = (i.as_u64(), v.as_u64()) {
            out.insert(ni as usize, di as usize);
        }
    }
    out
}

fn rare_bool_set(rare: Option<&Value>) -> HashSet<usize> {
    let mut out = HashSet::new();
    if let Some(arr) = rare.and_then(|v| v.get("index")).and_then(Value::as_array) {
        for item in arr {
            if let Some(i) = item.as_u64() {
                out.insert(i as usize);
            }
        }
    }
    out
}

fn parse_doc(doc: &Value, strings: &[String], fallback_frame_id: &str) -> Option<ParsedDoc> {
    let nodes = doc.get("nodes")?;
    let backend_arr = nodes.get("backendNodeId").and_then(Value::as_array)?;
    let count = backend_arr.len();
    let frame_id = match doc.get("frameId") {
        Some(Value::String(s)) if !s.is_empty() => s.clone(),
        Some(Value::Number(n)) => n.as_i64().map(|idx| str_at(strings, idx)).filter(|s| !s.is_empty()).unwrap_or_else(|| fallback_frame_id.to_string()),
        _ => fallback_frame_id.to_string(),
    };
    let url = doc.get("documentURL").and_then(Value::as_i64).map(|i| str_at(strings, i)).unwrap_or_default();

    let parent_arr = nodes.get("parentIndex").and_then(Value::as_array);
    let name_arr = nodes.get("nodeName").and_then(Value::as_array);
    let type_arr = nodes.get("nodeType").and_then(Value::as_array);
    let attr_arr = nodes.get("attributes").and_then(Value::as_array);
    let value_arr = nodes.get("nodeValue").and_then(Value::as_array);

    let mut parent_index = Vec::with_capacity(count);
    let mut node_name = Vec::with_capacity(count);
    let mut node_type = Vec::with_capacity(count);
    let mut backend_node_id = Vec::with_capacity(count);
    let mut attrs = Vec::with_capacity(count);
    let mut node_value = Vec::with_capacity(count);
    let mut children = vec![Vec::new(); count];

    for i in 0..count {
        let p = parent_arr.and_then(|a| a.get(i)).and_then(Value::as_i64).unwrap_or(-1);
        parent_index.push(p);
        if p >= 0 && (p as usize) < count {
            children[p as usize].push(i);
        }
        node_name.push(name_arr.and_then(|a| a.get(i)).and_then(Value::as_i64).map(|s| str_at(strings, s).to_ascii_lowercase()).unwrap_or_default());
        node_type.push(type_arr.and_then(|a| a.get(i)).and_then(Value::as_i64).unwrap_or(1));
        backend_node_id.push(backend_arr[i].as_i64().unwrap_or(0));
        node_value.push(value_arr.and_then(|a| a.get(i)).and_then(Value::as_i64).map(|s| str_at(strings, s)).unwrap_or_default());

        let mut map = HashMap::new();
        if let Some(pairs) = attr_arr.and_then(|a| a.get(i)).and_then(Value::as_array) {
            for chunk in pairs.chunks_exact(2) {
                if let (Some(k), Some(v)) = (chunk[0].as_i64(), chunk[1].as_i64()) {
                    map.insert(str_at(strings, k).to_ascii_lowercase(), str_at(strings, v));
                }
            }
        }
        attrs.push(map);
    }

    let mut bounds = HashMap::new();
    let mut visibility = HashMap::new();
    let mut opacity = HashMap::new();
    if let Some(layout) = doc.get("layout") {
        let node_indices = layout.get("nodeIndex").and_then(Value::as_array);
        let bounds_arr = layout.get("bounds").and_then(Value::as_array);
        let styles_arr = layout.get("styles").and_then(Value::as_array);
        let vis_pos = BASIC_COMPUTED_STYLES.iter().position(|&s| s == "visibility").unwrap_or(3);
        let op_pos = BASIC_COMPUTED_STYLES.iter().position(|&s| s == "opacity").unwrap_or(4);
        if let Some(node_indices) = node_indices {
            for (li, ni_val) in node_indices.iter().enumerate() {
                let Some(ni) = ni_val.as_u64().map(|n| n as usize) else { continue };
                if let Some(b) = bounds_arr.and_then(|a| a.get(li)).and_then(Value::as_array)
                    && b.len() >= 4
                {
                    let rect = [
                        b[0].as_f64().unwrap_or(0.0),
                        b[1].as_f64().unwrap_or(0.0),
                        b[2].as_f64().unwrap_or(0.0),
                        b[3].as_f64().unwrap_or(0.0),
                    ];
                    bounds.insert(ni, rect);
                }
                if let Some(srow) = styles_arr.and_then(|a| a.get(li)).and_then(Value::as_array) {
                    if let Some(v) = srow.get(vis_pos).and_then(Value::as_i64) {
                        visibility.insert(ni, str_at(strings, v));
                    }
                    if let Some(o) = srow.get(op_pos).and_then(Value::as_i64) {
                        opacity.insert(ni, str_at(strings, o));
                    }
                }
            }
        }
    }

    Some(ParsedDoc {
        frame_id,
        url,
        node_count: count,
        parent_index,
        node_name,
        node_type,
        backend_node_id,
        attrs,
        node_value,
        children,
        content_docs: sparse_usize_map(nodes.get("contentDocumentIndex")),
        shadow_types: sparse_str_map(nodes.get("shadowRootType"), strings),
        input_values: sparse_str_map(nodes.get("inputValue"), strings),
        text_values: sparse_str_map(nodes.get("textValue"), strings),
        checked: rare_bool_set(nodes.get("inputChecked")),
        selected: rare_bool_set(nodes.get("optionSelected")),
        clickable: rare_bool_set(nodes.get("isClickable")),
        bounds,
        visibility,
        opacity,
    })
}

fn collect_subtree_text(doc: &ParsedDoc, idx: usize, depth: usize) -> String {
    if depth > 12 {
        return String::new();
    }
    let nt = doc.node_type[idx];
    if nt == 3 || nt == 4 {
        return doc.node_value[idx].trim().to_string();
    }
    let tag = doc.node_name[idx].as_str();
    if NON_TEXT_TAGS.contains(&tag) || nt == 8 {
        return String::new();
    }
    let mut parts = Vec::new();
    for &c in &doc.children[idx] {
        let t = collect_subtree_text(doc, c, depth + 1);
        if !t.is_empty() {
            parts.push(t);
        }
    }
    parts.join(" ")
}

fn is_sensitive(tag: &str, attrs: &HashMap<String, String>) -> bool {
    if tag == "input" && attrs.get("type").is_some_and(|t| t.eq_ignore_ascii_case("password")) {
        return true;
    }
    attrs
        .get("autocomplete")
        .is_some_and(|ac| {
            let low = ac.to_ascii_lowercase();
            low.contains("password") || low.contains("one-time-code") || low.contains("cc-")
        })
}

fn classify_element(doc: &ParsedDoc, idx: usize) -> (&'static str, bool, bool) {
    let tag = doc.node_name[idx].as_str();
    let attrs = &doc.attrs[idx];
    let explicit_role = attrs.get("role").map(|s| s.as_str()).unwrap_or("");
    let clickable = doc.clickable.contains(&idx);
    match tag {
        "iframe" | "frame" => ("iframe", false, true),
        "a" if attrs.contains_key("href") || clickable => ("link", true, true),
        "button" => ("button", true, true),
        "summary" => ("button", true, true),
        "textarea" => ("textbox", true, true),
        "select" => ("combobox", true, true),
        "input" => match attrs.get("type").map(|s| s.to_ascii_lowercase()).as_deref() {
            Some("checkbox") => ("checkbox", true, true),
            Some("radio") => ("radio", true, true),
            Some("submit" | "button" | "reset" | "image") => ("button", true, true),
            Some("hidden") => ("hidden", false, false),
            _ => ("textbox", true, true),
        },
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => ("heading", false, true),
        "img" => ("image", false, true),
        "svg" => ("svg_root", false, true),
        "canvas" => ("canvas", false, true),
        "table" => ("table", false, true),
        "tr" => ("row", false, true),
        "td" | "th" => ("cell", false, true),
        "li" => ("listitem", false, true),
        "p" => ("paragraph", false, true),
        _ => match explicit_role {
            "button" => ("button", true, true),
            "link" => ("link", true, true),
            "textbox" | "searchbox" => ("textbox", true, true),
            "checkbox" | "switch" => ("checkbox", true, true),
            "radio" => ("radio", true, true),
            "combobox" | "listbox" => ("combobox", true, true),
            "tab" => ("tab", true, true),
            "menuitem" => ("menuitem", true, true),
            "heading" => ("heading", false, true),
            "alert" | "status" => ("status", false, true),
            _ if clickable => ("button", true, true),
            _ => ("generic", false, false),
        },
    }
}

fn escape_name(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}

struct WalkCtx<'a> {
    opts: &'a DomSnapshotRenderOpts,
    viewport: Option<(f64, f64)>,
    next_ref: usize,
    entries: Vec<RenderedEntry>,
    refs: Vec<DomSnapshotRef>,
    closed_shadow_nodes: usize,
    frames_captured: usize,
    oopif_queue: Vec<Vec<ParsedDoc>>,
}

impl<'a> WalkCtx<'a> {
    fn alloc_ref(&mut self, frame_id: &str, backend_node_id: i64, role: &str, name: &str) -> String {
        let id = format!("e{}", self.next_ref);
        self.next_ref += 1;
        self.refs.push(DomSnapshotRef {
            ref_id: id.clone(),
            frame_id: frame_id.to_string(),
            backend_node_id,
            role: role.to_string(),
            name: name.to_string(),
        });
        id
    }

    fn walk_doc(&mut self, docs: &[ParsedDoc], doc_idx: usize, depth: usize, in_closed_shadow: bool) {
        let Some(doc) = docs.get(doc_idx) else { return };
        self.frames_captured += 1;
        for i in 0..doc.node_count {
            if doc.parent_index[i] < 0 {
                self.walk_node(docs, doc, i, depth, in_closed_shadow);
            }
        }
    }

    fn walk_node(&mut self, docs: &[ParsedDoc], doc: &ParsedDoc, idx: usize, depth: usize, in_closed_shadow: bool) {
        if self.entries.len() >= self.opts.max_items {
            return;
        }
        if in_closed_shadow {
            self.closed_shadow_nodes += 1;
        }
        let nt = doc.node_type[idx];
        let tag = doc.node_name[idx].as_str();
        if NON_TEXT_TAGS.contains(&tag) || nt == 8 || nt == 7 || nt == 10 {
            return;
        }
        let next_closed = in_closed_shadow || doc.shadow_types.get(&idx).is_some_and(|s| s == "closed");

        // Document / DocumentFragment / ShadowRoot container: descend transparently.
        if nt == 9 || nt == 11 {
            for &c in &doc.children[idx] {
                self.walk_node(docs, doc, c, depth, next_closed);
            }
            return;
        }

        // Text / CDATA node.
        if nt == 3 || nt == 4 {
            if self.opts.interactive_only {
                return;
            }
            let text = doc.node_value[idx].trim();
            if snapshot::is_empty_text(text) {
                return;
            }
            self.entries.push(RenderedEntry {
                prefix: format!("{}- text \"{}\"", "  ".repeat(depth), escape_name(text)),
                frame_key: Some(doc.frame_id.clone()),
                ..Default::default()
            });
            return;
        }

        if nt != 1 {
            return;
        }

        // Visibility & viewport filters.
        if doc.visibility.get(&idx).is_some_and(|v| v == "hidden") || doc.opacity.get(&idx).is_some_and(|o| o == "0") {
            return;
        }
        let is_iframe = tag == "iframe" || tag == "frame";
        if let Some([x, y, w, h]) = doc.bounds.get(&idx).copied() {
            if w < 1.0 && h < 1.0 && !is_iframe && doc.children[idx].is_empty() {
                return;
            }
            if self.opts.only_within_viewport
                && let Some((vw, vh)) = self.viewport
                && (x + w <= 0.0 || y + h <= 0.0 || x >= vw || y >= vh)
            {
                return;
            }
        }

        let (role, interactive, semantic) = classify_element(doc, idx);
        if role == "hidden" {
            return;
        }

        let attrs = &doc.attrs[idx];
        let sensitive = is_sensitive(tag, attrs);
        let raw_name = attrs
            .get("aria-label")
            .cloned()
            .filter(|s| !s.trim().is_empty())
            .or_else(|| attrs.get("title").cloned().filter(|s| !s.trim().is_empty()))
            .or_else(|| attrs.get("placeholder").cloned().filter(|s| !s.trim().is_empty()))
            .or_else(|| attrs.get("alt").cloned().filter(|s| !s.trim().is_empty()))
            .or_else(|| {
                if interactive || role == "heading" || role == "listitem" || role == "cell" || role == "status" {
                    let t = collect_subtree_text(doc, idx, 0);
                    (!t.is_empty()).then_some(t)
                } else {
                    None
                }
            })
            .unwrap_or_default();
        let name = raw_name.trim().to_string();

        let mut details_parts = Vec::new();
        if sensitive {
            let raw_val = if tag == "textarea" { doc.text_values.get(&idx) } else { doc.input_values.get(&idx) };
            let state = if raw_val.is_some_and(|v| !v.is_empty()) { "filled" } else { "empty" };
            details_parts.push(format!("sensitive={state}"));
        } else if role == "textbox" || role == "combobox" {
            let val = if tag == "textarea" { doc.text_values.get(&idx) } else { doc.input_values.get(&idx) };
            if let Some(val) = val.filter(|v| !v.is_empty()) {
                details_parts.push(format!("value=\"{}\"", escape_name(val)));
            }
        } else if role == "checkbox" || role == "radio" {
            details_parts.push(format!("checked={}", doc.checked.contains(&idx)));
        } else if tag == "option" && doc.selected.contains(&idx) {
            details_parts.push("selected=true".into());
        }
        if is_iframe && let Some(src) = attrs.get("src").filter(|s| !s.is_empty()) {
            details_parts.push(format!("src={src}"));
        }
        let details = (!details_parts.is_empty()).then(|| details_parts.join(" "));

        let should_emit = if self.opts.interactive_only {
            interactive || is_iframe || role == "status"
        } else {
            interactive || semantic || !name.is_empty() || !doc.children[idx].is_empty()
        };

        let child_depth = if should_emit {
            let ref_id = (interactive || is_iframe)
                .then(|| self.alloc_ref(&doc.frame_id, doc.backend_node_id[idx], role, &name));
            let prefix = if name.is_empty() {
                format!("{}- {}", "  ".repeat(depth), role)
            } else {
                format!("{}- {} \"{}\"", "  ".repeat(depth), role, escape_name(&name))
            };
            self.entries.push(RenderedEntry {
                prefix,
                details,
                selector: None,
                role: Some(role.to_string()),
                identity_name: (!name.is_empty()).then_some(name),
                ref_id,
                frame_key: Some(doc.frame_id.clone()),
            });
            depth + 1
        } else {
            depth
        };

        // Interactive leaves already consumed their own label text; skip redundant direct text children, keep elements/shadow roots.
        let skip_child_text = interactive && matches!(role, "button" | "link");
        for &c in &doc.children[idx] {
            if skip_child_text && matches!(doc.node_type[c], 3 | 4) {
                continue;
            }
            self.walk_node(docs, doc, c, child_depth, next_closed);
        }

        if is_iframe {
            if let Some(&child_doc_idx) = doc.content_docs.get(&idx) {
                self.walk_doc(docs, child_doc_idx, child_depth, false);
            } else if !self.oopif_queue.is_empty() {
                let src = attrs.get("src").map(|s| s.as_str()).unwrap_or("");
                let pos = self
                    .oopif_queue
                    .iter()
                    .position(|odocs| odocs.first().is_some_and(|d| !src.is_empty() && (d.url == src || d.url.ends_with(src))))
                    .unwrap_or(0);
                let odocs = self.oopif_queue.remove(pos);
                self.walk_doc(&odocs, 0, child_depth, false);
            }
        }
    }
}

/// Decodes and renders one or more `DOMSnapshot.captureSnapshot` replies (main + OOPIFs) into compacted entries and globally unique refs.
pub fn render_dom_snapshot(
    docs_by_frame: &[(String, Value)],
    viewport: Option<(f64, f64)>,
    opts: &DomSnapshotRenderOpts,
) -> DomSnapshotOutput {
    let mut parsed_groups: Vec<Vec<ParsedDoc>> = Vec::new();
    for (fallback_frame_id, reply) in docs_by_frame {
        let strings: Vec<String> = reply
            .get("strings")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(|v| v.as_str().unwrap_or_default().to_string()).collect())
            .unwrap_or_default();
        let mut docs = Vec::new();
        if let Some(raw_docs) = reply.get("documents").and_then(Value::as_array) {
            for (idx, raw) in raw_docs.iter().enumerate() {
                let fallback = if idx == 0 { fallback_frame_id.clone() } else { format!("{fallback_frame_id}-sub{idx}") };
                if let Some(parsed) = parse_doc(raw, &strings, &fallback) {
                    docs.push(parsed);
                }
            }
        }
        if !docs.is_empty() {
            parsed_groups.push(docs);
        }
    }

    let mut ctx = WalkCtx {
        opts,
        viewport,
        next_ref: 1,
        entries: Vec::new(),
        refs: Vec::new(),
        closed_shadow_nodes: 0,
        frames_captured: 0,
        oopif_queue: if parsed_groups.len() > 1 { parsed_groups.split_off(1) } else { Vec::new() },
    };

    if let Some(main_docs) = parsed_groups.first() {
        ctx.walk_doc(main_docs, 0, 0, false);
    }
    while !ctx.oopif_queue.is_empty() && ctx.entries.len() < opts.max_items {
        let remaining = ctx.oopif_queue.remove(0);
        ctx.walk_doc(&remaining, 0, 0, false);
    }

    let entries = if opts.compact { snapshot::compact_entries(ctx.entries) } else { ctx.entries };
    DomSnapshotOutput {
        entries,
        refs: ctx.refs,
        closed_shadow_nodes: ctx.closed_shadow_nodes,
        frames_captured: ctx.frames_captured,
    }
}

/// Captures `DOMSnapshot.captureSnapshot` across the main document and any out-of-process frames without focusing or reloading frames.
pub async fn capture(page: &Arc<TabPage>, _tab_state: &PageTab, options: &snapshot::Options) -> Result<String> {
    page.ensure_no_dialog()?;
    let main = page.main_frame();
    let main_reply = page.driver().dom_snapshot(None, BASIC_COMPUTED_STYLES).await?;
    let mut docs_by_frame = vec![(main.clone(), main_reply)];

    for frame in page.frames().into_iter().filter(|f| f.id != main).take(MAX_FRAMES) {
        let frame_id = brs_core::FrameId::from(frame.id.clone());
        if let Ok(reply) = page.driver().dom_snapshot(Some(&frame_id), BASIC_COMPUTED_STYLES).await {
            docs_by_frame.push((frame.id, reply));
        }
    }

    let only_within_viewport = options.scope.as_deref() == Some("viewport");
    let viewport = if only_within_viewport {
        page.driver().viewport().await.ok().map(|v| (v.width, v.height))
    } else {
        None
    };

    let output = render_dom_snapshot(
        &docs_by_frame,
        viewport,
        &DomSnapshotRenderOpts {
            only_within_viewport,
            interactive_only: options.interactive,
            compact: options.compact,
            max_items: options.max_items.max(1) as usize,
        },
    );

    let lines: Vec<String> = output.entries.iter().map(|e| snapshot::format_line(e, e.ref_id.as_deref())).collect();
    let text = match &options.find {
        Some(query) => snapshot::find_lines(&lines, query, options.context)?,
        None => lines.join("\n"),
    };
    Ok(snapshot::cap_chars(brs_core::redact::redact_secrets_in_str(&text), options.max_chars))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn captures_closed_shadow_dom_controls() {
        let strings = vec![
            "f-main", "https://example.test/", "DIV", "#document-fragment", "BUTTON", "#text", "closed", "Shadow Pay",
        ];
        let reply = json!({
            "strings": strings,
            "documents": [{
                "frameId": 0,
                "documentURL": 1,
                "nodes": {
                    "parentIndex": [-1, 0, 1, 2],
                    "nodeName": [2, 3, 4, 5],
                    "nodeType": [1, 11, 1, 3],
                    "backendNodeId": [10, 11, 12, 13],
                    "attributes": [[], [], [], []],
                    "nodeValue": [-1, -1, -1, 7],
                    "shadowRootType": { "index": [1], "value": [6] }
                }
            }]
        });
        let out = render_dom_snapshot(&[("f-main".into(), reply)], None, &DomSnapshotRenderOpts::default());
        assert!(out.closed_shadow_nodes >= 1, "closed shadow descendants must be traversed");
        assert!(out.refs.iter().any(|r| r.role == "button" && r.name == "Shadow Pay" && r.backend_node_id == 12));
        let rendered: Vec<String> = out.entries.iter().map(|e| snapshot::format_line(e, e.ref_id.as_deref())).collect();
        assert_eq!(rendered, vec!["- button \"Shadow Pay\" [ref=e1]"]);
    }

    #[test]
    fn assigns_unique_refs_across_oopif_colliding_backend_node_ids() {
        let main_reply = json!({
            "strings": ["f-main", "https://app.test/", "DIV", "BUTTON", "#text", "Main Action", "IFRAME", "src", "https://pay.test/frame"],
            "documents": [{
                "frameId": 0,
                "documentURL": 1,
                "nodes": {
                    "parentIndex": [-1, 0, 1, 0],
                    "nodeName": [2, 3, 4, 6],
                    "nodeType": [1, 1, 3, 1],
                    "backendNodeId": [1, 21, 22, 30],
                    "attributes": [[], [], [], [7, 8]],
                    "nodeValue": [-1, -1, 5, -1]
                }
            }]
        });
        let oopif_reply = json!({
            "strings": ["f-oopif", "https://pay.test/frame", "BUTTON", "#text", "Pay Now"],
            "documents": [{
                "frameId": 0,
                "documentURL": 1,
                "nodes": {
                    "parentIndex": [-1, 0],
                    "nodeName": [2, 3],
                    "nodeType": [1, 3],
                    "backendNodeId": [21, 22],
                    "attributes": [[], []],
                    "nodeValue": [-1, 4]
                }
            }]
        });
        let out = render_dom_snapshot(
            &[("f-main".into(), main_reply), ("f-oopif".into(), oopif_reply)],
            None,
            &DomSnapshotRenderOpts::default(),
        );
        let buttons: Vec<&DomSnapshotRef> = out.refs.iter().filter(|r| r.role == "button").collect();
        assert_eq!(buttons.len(), 2);
        assert_ne!(buttons[0].ref_id, buttons[1].ref_id);
        assert_eq!(buttons[0].backend_node_id, 21);
        assert_eq!(buttons[1].backend_node_id, 21);
        assert_eq!(buttons[0].frame_id, "f-main");
        assert_eq!(buttons[1].frame_id, "f-oopif");
    }

    #[test]
    fn masks_sensitive_passwords_and_filters_viewport() {
        let reply = json!({
            "strings": [
                "f-main", "https://login.test/", "DIV", "INPUT", "type", "password",
                "BUTTON", "#text", "Visible Submit", "Offscreen Link", "A", "href", "#far",
                "s3cr3t-pw", "visible", "1"
            ],
            "documents": [{
                "frameId": 0,
                "documentURL": 1,
                "nodes": {
                    "parentIndex": [-1, 0, 0, 2, 0, 4],
                    "nodeName": [2, 3, 6, 7, 10, 7],
                    "nodeType": [1, 1, 1, 3, 1, 3],
                    "backendNodeId": [1, 2, 3, 4, 5, 6],
                    "attributes": [[], [4, 5], [], [], [11, 12], []],
                    "nodeValue": [-1, -1, -1, 8, -1, 9],
                    "inputValue": { "index": [1], "value": [13] }
                },
                "layout": {
                    "nodeIndex": [1, 2, 4],
                    "bounds": [
                        [10.0, 20.0, 200.0, 32.0],
                        [10.0, 60.0, 120.0, 32.0],
                        [10.0, 2500.0, 120.0, 20.0]
                    ],
                    "styles": [
                        [0,0,0,14,15,0,0,0,0,0,0,0,0,0,0,0],
                        [0,0,0,14,15,0,0,0,0,0,0,0,0,0,0,0],
                        [0,0,0,14,15,0,0,0,0,0,0,0,0,0,0,0]
                    ]
                }
            }]
        });
        let out = render_dom_snapshot(
            &[("f-main".into(), reply)],
            Some((1280.0, 800.0)),
            &DomSnapshotRenderOpts { only_within_viewport: true, ..Default::default() },
        );
        let text = out.entries.iter().map(|e| snapshot::format_line(e, e.ref_id.as_deref())).collect::<Vec<_>>().join("\n");
        assert!(!text.contains("s3cr3t-pw"), "password must never leak: {text}");
        assert!(text.contains("sensitive=filled"), "expected sensitive marker: {text}");
        assert!(text.contains("Visible Submit"), "{text}");
        assert!(!text.contains("Offscreen Link"), "offscreen element must be excluded: {text}");
    }
}
