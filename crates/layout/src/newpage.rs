// Copyright 2026 Chris Wells
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! A new page's margins and the document built from the New dialog (rung 5,
//! docs/bbq/2026-11-10-rung-5-new-and-insert.md, Defaulted "New page margins"). The margins
//! clear the docked left, right and top toolbars and the footers of every device the page
//! targets, rounded up to whole rhythm units, so a region that fills the margins passes lint
//! rule L06. The floating toolbar moves, so it is neither cleared nor linted.

use quadrule_model::blank::{RhythmPreset, blank_document};
use quadrule_model::{Document, Margins, Orientation, RhythmType};
use quadrule_profiles::{Profile, ProfileError, active};

/// The thickness each side of the page must clear on `p`, in device pixels: the docked toolbars
/// on the left, right and top, and the footers at the bottom (`Margins` order: top, right,
/// bottom, left).
///
/// For a profile made by [`Profile::oriented`] for a landscape design (rung 8b) the sides are the
/// design's, with the device's zones turned into its frame: the design's top clears the device's
/// right toolbar, its right the footers, its bottom the left toolbar and its left the top toolbar.
pub fn zone_thickness_px(p: &Profile) -> Margins {
    // The device's own frame first, whichever way the design is held.
    let dev = p.oriented(Orientation::Portrait);
    let (w, h) = (f64::from(dev.width_px), f64::from(dev.height_px));
    let mut m = Margins::all(0.0);
    for z in &dev.safe_zones {
        let (x, y, zw, zh) = z.rect;
        let (x, y, zw, zh) = (f64::from(x), f64::from(y), f64::from(zw), f64::from(zh));
        match z.name.as_str() {
            "toolbar_left" => m.left = m.left.max(x + zw),
            "toolbar_right" => m.right = m.right.max(w - x),
            "toolbar_top" => m.top = m.top.max(y + zh),
            n if n.starts_with("footer_") => m.bottom = m.bottom.max(h - y),
            _ => {}
        }
    }
    if p.turned {
        Margins {
            top: m.right,
            right: m.bottom,
            bottom: m.left,
            left: m.top,
        }
    } else {
        m
    }
}

/// Margins, in mm, that clear the docked toolbars and the footers of every profile in
/// `profiles`: each the least whole number of rhythm units (`h_unit_mm` across, `v_unit_mm`
/// down) that is thick enough on every device.
pub fn clearing_margins(profiles: &[Profile], h_unit_mm: f64, v_unit_mm: f64) -> Margins {
    // The least whole number of units whose length is at least `need_px` on every profile.
    let side = |unit_mm: f64, need: &dyn Fn(&Profile) -> f64| -> f64 {
        let mut n = 1.0;
        while profiles
            .iter()
            .any(|p| p.mm_to_px(n * unit_mm) < need(p) - 1e-9)
        {
            n += 1.0;
        }
        n * unit_mm
    };
    Margins {
        top: side(v_unit_mm, &|p| zone_thickness_px(p).top),
        right: side(h_unit_mm, &|p| zone_thickness_px(p).right),
        bottom: side(v_unit_mm, &|p| zone_thickness_px(p).bottom),
        left: side(h_unit_mm, &|p| zone_thickness_px(p).left),
    }
}

/// What the New dialog asks for.
#[derive(Clone, Debug, PartialEq)]
pub struct NewPage {
    /// The title.
    pub title: String,
    /// The profiles the page targets, in order: the first is the one it is designed on (the primary).
    /// At least one; each is a built-in or one of the user's own (ADR-016). The file holds exactly these.
    pub profile_ids: Vec<String>,
    /// The rhythm to start from.
    pub rhythm: RhythmPreset,
    /// Which way the page is held (rung 8b): portrait, or landscape, whose margins clear the
    /// device's zones turned into the design's frame.
    pub orientation: Orientation,
}

impl NewPage {
    /// The profile the page is designed on: the first one chosen.
    pub fn primary_id(&self) -> Option<&str> {
        self.profile_ids.first().map(String::as_str)
    }
}

/// The blank template for `spec`: targeting exactly the profiles in `spec.profile_ids`, the first
/// the primary and no others (docs/bbq/2026-12-08-new-file-profiles.md, Q4), margins clearing the
/// toolbars and footers of all of them, `now` as the created and modified time (RFC 3339). Paper
/// profiles keep their 300 PPI; when the primary is a paper size the margins are whole rhythm
/// units at least the paper profile's own (10 mm; rung 13b bbq, Defaulted "Paper margins"), and
/// any other paper size in the set counts the same (Q10). No profiles, or one this computer lacks,
/// is an error.
pub fn new_document(spec: &NewPage, now: &str) -> Result<Document, ProfileError> {
    let mut seen = std::collections::BTreeSet::new();
    let ids: Vec<&str> = spec
        .profile_ids
        .iter()
        .map(String::as_str)
        .filter(|id| seen.insert(*id))
        .collect();
    let Some(&first) = ids.first() else {
        return Err(ProfileError::Unknown(String::new()));
    };
    let primary = active::lookup(first)?;
    let others: Vec<&str> = ids[1..].to_vec();
    let mut profiles = vec![primary.oriented(spec.orientation)];
    for id in &others {
        profiles.push(active::lookup(id)?.oriented(spec.orientation));
    }
    let unit = spec.rhythm.unit_mm();
    // The margins are whole steps of what snapping uses: for an isometric rhythm, a column
    // across and half a side down.
    let (step_x, step_y) = spec.rhythm.steps_mm();
    let mut margins = clearing_margins(&profiles, step_x, step_y);
    // The paper's own margins, rounded up to whole steps, when they are more than one step; the
    // strictest of every paper profile in the set (Q10).
    for paper in profiles.iter().filter(|p| p.is_paper()) {
        let m = &paper.default_margins_mm;
        let up = |own: f64, step: f64| (own / step - 1e-9).ceil().max(1.0) * step;
        margins = Margins {
            top: margins.top.max(up(m.top, step_y)),
            right: margins.right.max(up(m.right, step_x)),
            bottom: margins.bottom.max(up(m.bottom, step_y)),
            left: margins.left.max(up(m.left, step_x)),
        };
    }
    let mut doc = blank_document(&spec.title, &primary.id, &others, unit, margins, now);
    doc.page.orientation = spec.orientation;
    if spec.rhythm.is_isometric() {
        doc.rhythm.rhythm_type = RhythmType::Isometric;
        doc.rhythm.side_mm = Some(unit);
    }
    Ok(doc)
}
