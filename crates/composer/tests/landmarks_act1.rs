//! Pilot over an Act 1 walkthrough that reaches campaign-landmark zones,
//! asserting the composer surfaces each on-route zone's landmarks. Complements
//! pilot_act1.rs (the opening sequence) and gives the landmark content added to
//! the layout data real coverage through the full parse -> session -> engines
//! -> composer pipeline.

use composer::{compose, layouts_by_area};
use content::compile::{Variant, compile_route_pack};
use content::game_data::load_vendored;
use content::layouts::load_all_layouts;
use route_engine::RouteEngine;
use session::{SessionEvent, SessionTracker};
use task_engine::TaskEngine;

#[test]
fn walkthrough_surfaces_on_route_landmarks() {
    let (areas, _) = load_vendored().unwrap();
    let pack = compile_route_pack(Variant::LeagueStart).unwrap();
    let mut engine = RouteEngine::from_pack(&pack, areas.clone());
    let tasks = TaskEngine::new(areas.clone());
    let layouts = layouts_by_area(load_all_layouts().unwrap());
    let mut tracker = SessionTracker::new(areas.clone());

    let text = std::fs::read_to_string(replay::fixtures_dir().join("act1-landmarks.log")).unwrap();

    // Record each distinct zone that surfaced a landmark, alongside its
    // composed landmark views, as the fixture walks the route.
    let mut surfaced: Vec<(String, Vec<composer::LandmarkView>)> = Vec::new();
    for line in text.lines() {
        for ev in tracker.on_raw(&event_parser::parse_line(line)) {
            if let SessionEvent::AreaEntered {
                area_id,
                new_instance,
                ..
            } = &ev
            {
                engine.on_area_entered(area_id, *new_instance);
                let m = compose(&engine, &tasks, &layouts, &areas, None);
                if !m.landmarks.is_empty() && surfaced.last().map(|(z, _)| z) != Some(&m.zone_name)
                {
                    surfaced.push((m.zone_name.clone(), m.landmarks.clone()));
                }
            }
        }
    }

    let zones: Vec<&str> = surfaced.iter().map(|(z, _)| z.as_str()).collect();
    assert_eq!(
        zones,
        vec!["The Climb", "The Upper Prison"],
        "on-route landmark zones should surface in order"
    );

    // Each surfaced landmark is authored unaudited (not stale) and names its
    // zone; spot-check the reward tags that make them useful while leveling.
    for (_, lms) in &surfaced {
        assert!(lms.iter().all(|l| !l.stale));
    }
    let climb = &surfaced[0].1;
    assert!(
        climb
            .iter()
            .any(|l| l.name == "The Climb" && l.reward.is_some())
    );
    let prison = &surfaced[1].1;
    assert!(
        prison
            .iter()
            .any(|l| l.name == "The Upper Prison" && l.reward.as_deref() == Some("Flasks"))
    );
}
