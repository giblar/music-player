use gtk4 as gtk;
use gtk::glib;
use gtk::prelude::*;
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Smoothly animates a `gtk::Adjustment` (e.g. ScrolledWindow vadjustment) to `target`
/// at ~60fps using an ease-out cubic curve. Passing a shared `generation` counter cancels
/// any in-flight scroll animation automatically when a new target arrives.
pub fn animate_adjustment_to(
    adj: &gtk::Adjustment,
    target: f64,
    duration_ms: u64,
    generation: &Rc<Cell<u64>>,
) {
    let next_gen = generation.get().wrapping_add(1);
    generation.set(next_gen);

    let start_val = adj.value();
    let max_val = (adj.upper() - adj.page_size()).max(0.0);
    let clamped_target = target.clamp(0.0, max_val);

    if (clamped_target - start_val).abs() < 1.0 || duration_ms == 0 {
        adj.set_value(clamped_target);
        return;
    }

    let start_time = Instant::now();
    let duration = Duration::from_millis(duration_ms);
    let adj_weak = adj.downgrade();
    let gen_clone = generation.clone();

    glib::timeout_add_local(Duration::from_millis(16), move || {
        if gen_clone.get() != next_gen {
            return glib::ControlFlow::Break;
        }
        let Some(adj_live) = adj_weak.upgrade() else {
            return glib::ControlFlow::Break;
        };

        let elapsed = start_time.elapsed();
        let t = (elapsed.as_secs_f64() / duration.as_secs_f64()).clamp(0.0, 1.0);
        // Ease-out cubic: snappy start, crisp settle
        let eased = 1.0 - (1.0 - t).powi(3);
        let current = start_val + (clamped_target - start_val) * eased;
        adj_live.set_value(current);

        if t >= 1.0 {
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });
}

/// Applies a temporary CSS animation class to `widget` and removes it after `duration_ms`
/// so the animation can be cleanly re-triggered on subsequent events (e.g. track skip).
pub fn trigger_temp_class(widget: &impl IsA<gtk::Widget>, class_name: &'static str, duration_ms: u64) {
    widget.remove_css_class(class_name);
    let weak = widget.downgrade();

    // Defer add by 1 tick so GTK restarts the CSS keyframe animation reliably
    glib::idle_add_local_once(move || {
        let Some(w) = weak.upgrade() else {
            return;
        };
        w.add_css_class(class_name);
        let weak_rm = w.downgrade();
        glib::timeout_add_local_once(Duration::from_millis(duration_ms), move || {
            if let Some(w2) = weak_rm.upgrade() {
                w2.remove_css_class(class_name);
            }
        });
    });
}

/// Builds a compact 4-bar Neobrutalist equalizer indicator widget.
/// Toggle the `.muse-eq-playing` CSS class on the returned box to start/stop animation.
pub fn create_equalizer_widget() -> gtk::Box {
    let eq = gtk::Box::new(gtk::Orientation::Horizontal, 3);
    eq.set_valign(gtk::Align::Center);
    eq.set_size_request(26, 22);
    eq.add_css_class("muse-eq");

    for idx in 1..=4 {
        let bar = gtk::Box::new(gtk::Orientation::Vertical, 0);
        bar.set_size_request(4, 18);
        bar.set_valign(gtk::Align::End);
        bar.add_css_class("muse-eq-bar");
        bar.add_css_class(&format!("muse-eq-bar-{}", idx));
        eq.append(&bar);
    }

    eq
}
