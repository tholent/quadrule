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

//! New… attaches exactly the ticked profiles (docs/bbq/2026-12-08-new-file-profiles.md, Q4 to Q10).
//! Headless. Each test prints one structured `CHECK` line (run with `-- --nocapture`).

use quadrule_layout::newpage::{NewPage, clearing_margins, new_document};
use quadrule_model::blank::RhythmPreset;
use quadrule_model::sample::{MANTA_ID, NOMAD_ID};
use quadrule_profiles::{builtin, builtin_ids};
use quadrule_ui::Viewer;

const PAPER_A4: &str = "paper.a4";

fn pass(ok: bool) -> &'static str {
    if ok { "pass" } else { "fail" }
}

fn spec(ids: &[&str]) -> NewPage {
    NewPage {
        title: "Chosen".into(),
        profile_ids: ids.iter().map(|s| s.to_string()).collect(),
        rhythm: RhythmPreset::Handwriting,
        orientation: quadrule_model::Orientation::Portrait,
    }
}

#[test]
fn a_page_holds_exactly_the_ticked_profiles_in_order() {
    let now = "2026-12-08T00:00:00Z";
    let one = new_document(&spec(&[NOMAD_ID]), now).unwrap();
    let two = new_document(&spec(&[NOMAD_ID, MANTA_ID]), now).unwrap();
    let mix = new_document(&spec(&[PAPER_A4, MANTA_ID, NOMAD_ID]), now).unwrap();
    let again = new_document(&spec(&[MANTA_ID, MANTA_ID]), now).unwrap();
    let ok = one.profile_ids() == [NOMAD_ID]
        && one.primary_profile_id == NOMAD_ID
        && two.profile_ids() == [NOMAD_ID, MANTA_ID]
        && mix.profile_ids() == [PAPER_A4, MANTA_ID, NOMAD_ID]
        && mix.primary_profile_id == PAPER_A4
        && again.profile_ids() == [MANTA_ID];
    println!(
        "\nCHECK crate=ui name=new_profiles_exact result={} one={:?} two={:?} mix={:?}",
        pass(ok),
        one.profile_ids(),
        two.profile_ids(),
        mix.profile_ids()
    );
    assert!(ok);
}

#[test]
fn no_profile_is_an_error_not_a_page() {
    let none = new_document(&spec(&[]), "2026-12-08T00:00:00Z");
    let missing = new_document(&spec(&["no.such.profile"]), "2026-12-08T00:00:00Z");
    let ok = none.is_err() && missing.is_err();
    println!(
        "\nCHECK crate=ui name=new_profiles_none result={} none_is_err={} missing_is_err={}",
        pass(ok),
        none.is_err(),
        missing.is_err()
    );
    assert!(ok);
}

#[test]
fn a_mixed_page_takes_the_strictest_margins() {
    let now = "2026-12-08T00:00:00Z";
    let paper = new_document(&spec(&[PAPER_A4]), now)
        .unwrap()
        .page
        .margins_mm;
    let manta = new_document(&spec(&[MANTA_ID]), now)
        .unwrap()
        .page
        .margins_mm;
    let mix = new_document(&spec(&[PAPER_A4, MANTA_ID]), now)
        .unwrap()
        .page
        .margins_mm;
    let most = |a: f64, b: f64, c: f64| a.max(b) >= c - 1e-9 && c >= a.max(b) - 1e-9;
    let ok = most(paper.top, manta.top, mix.top)
        && most(paper.right, manta.right, mix.right)
        && most(paper.bottom, manta.bottom, mix.bottom)
        && most(paper.left, manta.left, mix.left);
    // Every ticked device's toolbars are still cleared.
    let profiles: Vec<_> = [PAPER_A4, MANTA_ID]
        .iter()
        .map(|id| builtin(id).unwrap())
        .collect();
    let floor = clearing_margins(&profiles, 6.0, 6.0);
    let clears = mix.left >= floor.left - 1e-9 && mix.top >= floor.top - 1e-9;
    println!(
        "\nCHECK crate=ui name=new_profiles_margins result={} strictest={ok} clears_devices={clears}",
        pass(ok && clears)
    );
    assert!(ok && clears);
}

#[test]
fn the_remembered_set_drops_what_the_registry_lacks() {
    let mut v = quadrule_ui::ViewerUi::new(Viewer::default());
    v.set_new_profiles(&[
        NOMAD_ID.to_string(),
        "gone.profile".to_string(),
        MANTA_ID.to_string(),
        NOMAD_ID.to_string(),
    ]);
    let kept = v.new_profiles();
    let fresh = quadrule_ui::ViewerUi::new(Viewer::default()).new_profiles();
    let ok = kept == [NOMAD_ID, MANTA_ID] && fresh.is_empty();
    println!(
        "\nCHECK crate=ui name=new_profiles_remembered result={} kept={kept:?} first_run_empty={}",
        pass(ok),
        fresh.is_empty()
    );
    assert!(ok);
}

#[test]
fn the_viewer_shows_the_primary_of_the_chosen_set() {
    let mut v = Viewer::default();
    v.open_new(&spec(&[NOMAD_ID])).unwrap();
    let only = v.profile_ids();
    let ok = only == [NOMAD_ID] && v.profile_id == NOMAD_ID && builtin_ids().count() >= 2;
    println!(
        "\nCHECK crate=ui name=new_profiles_viewer result={} ids={only:?}",
        pass(ok)
    );
    assert!(ok);
}
