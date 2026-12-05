//! The items as trayctl prints them for scripts: JSON like the wire's, except that
//! `item_is_menu` is always there. A script reads this, so it changes only with the
//! changelog.

use serde::Serialize;

use crate::protocol::MinimalTrayItem;

#[cfg(test)]
mod tests;

fn is_false(b: &bool) -> bool {
    !b
}

/// One item as printed: the wire's fields, `item_is_menu` included when `false`.
#[derive(Serialize)]
struct PrintedItem<'a> {
    app_id: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<&'a str>,
    status: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    icon_handle: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    category: Option<&'a str>,
    item_is_menu: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    tooltip_title: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tooltip_description: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    overlay_icon_handle: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    icon_theme_path: Option<&'a str>,
    #[serde(skip_serializing_if = "is_false")]
    has_pixmap: bool,
    #[serde(skip_serializing_if = "is_false")]
    overlay_has_pixmap: bool,
}

impl<'a> From<&'a MinimalTrayItem> for PrintedItem<'a> {
    fn from(item: &'a MinimalTrayItem) -> Self {
        Self {
            app_id: &item.app_id,
            title: item.title.as_deref(),
            status: &item.status,
            icon_handle: item.icon_handle.as_deref(),
            category: item.category.as_deref(),
            item_is_menu: item.item_is_menu,
            tooltip_title: item.tooltip_title.as_deref(),
            tooltip_description: item.tooltip_description.as_deref(),
            overlay_icon_handle: item.overlay_icon_handle.as_deref(),
            icon_theme_path: item.icon_theme_path.as_deref(),
            has_pixmap: item.has_pixmap,
            overlay_has_pixmap: item.overlay_has_pixmap,
        }
    }
}

fn printed(items: &[MinimalTrayItem]) -> Vec<PrintedItem<'_>> {
    items.iter().map(PrintedItem::from).collect()
}

/// `items` as an indented JSON array (`trayctl items`).
pub fn items_pretty(items: &[MinimalTrayItem]) -> String {
    // Plain strings and booleans: serializing can't fail.
    serde_json::to_string_pretty(&printed(items)).unwrap_or_default()
}

/// `items` as a JSON array on one line (`trayctl subscribe`, one per change).
pub fn items_line(items: &[MinimalTrayItem]) -> String {
    serde_json::to_string(&printed(items)).unwrap_or_default()
}
