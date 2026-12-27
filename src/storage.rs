use crate::models::CareerPlan;
use wasm_bindgen::JsCast;
use web_sys::{window, Blob, BlobPropertyBag, HtmlAnchorElement, Url};

const STORAGE_KEY: &str = "uma-assist-gm-careers-v1";
const THEME_KEY: &str = "uma-assist-theme";
const RATES_KEY: &str = "uma-assist-stat-goals-v1";

pub fn load_target_rates() -> [f64; 6] {
    let defaults = [1500.0, 900.0, 1100.0, 600.0, 900.0, 1500.0];
    let Some(win) = window() else { return defaults };
    if let Ok(Some(storage)) = win.local_storage() {
        if let Ok(Some(json)) = storage.get_item(RATES_KEY) {
            if let Ok(parsed) = serde_json::from_str::<[f64; 6]>(&json) {
                return parsed;
            }
        }
    }
    defaults
}

pub fn save_target_rates(rates: &[f64; 6]) {
    let Some(win) = window() else { return };
    if let Ok(Some(storage)) = win.local_storage() {
        if let Ok(json) = serde_json::to_string(rates) {
            let _ = storage.set_item(RATES_KEY, &json);
        }
    }
}

pub fn load_theme() -> String {
    let Some(win) = window() else {
        return "dark".to_string();
    };
    if let Ok(Some(storage)) = win.local_storage() {
        if let Ok(Some(val)) = storage.get_item(THEME_KEY) {
            if val == "light" || val == "dark" {
                return val;
            }
        }
    }
    "dark".to_string()
}

pub fn apply_and_save_theme(theme: &str) {
    let Some(win) = window() else { return };
    if let Ok(Some(storage)) = win.local_storage() {
        let _ = storage.set_item(THEME_KEY, theme);
    }
    if let Some(doc) = win.document() {
        if let Some(root) = doc.document_element() {
            let _ = root.set_attribute("data-theme", theme);
        }
    }
}

pub fn load_careers() -> Vec<CareerPlan> {
    let Some(win) = window() else {
        return vec![CareerPlan::new(
            "default-run".to_string(),
            "My Grandmasters Run".to_string(),
        )];
    };
    if let Ok(Some(storage)) = win.local_storage() {
        if let Ok(Some(json)) = storage.get_item(STORAGE_KEY) {
            if let Ok(parsed) = serde_json::from_str::<Vec<CareerPlan>>(&json) {
                if !parsed.is_empty() {
                    return parsed;
                }
            }
        }
    }
    vec![CareerPlan::new(
        "default-run".to_string(),
        "My Grandmasters Run".to_string(),
    )]
}

pub fn save_careers(careers: &[CareerPlan]) {
    let Some(win) = window() else { return };
    if let Ok(Some(storage)) = win.local_storage() {
        if let Ok(json) = serde_json::to_string(careers) {
            let _ = storage.set_item(STORAGE_KEY, &json);
        }
    }
}

pub fn download_json(filename: &str, json: &str) {
    let Some(win) = window() else { return };
    let Some(doc) = win.document() else { return };

    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(json));
    let opts = BlobPropertyBag::new();
    opts.set_type("application/json");
    let Ok(blob) = Blob::new_with_str_sequence_and_options(&parts, &opts) else {
        return;
    };
    let Ok(url) = Url::create_object_url_with_blob(&blob) else {
        return;
    };
    let Ok(el) = doc.create_element("a") else {
        return;
    };
    let Ok(anchor) = el.dyn_into::<HtmlAnchorElement>() else {
        return;
    };
    anchor.set_href(&url);
    anchor.set_download(filename);
    anchor.click();
    let _ = Url::revoke_object_url(&url);
}
