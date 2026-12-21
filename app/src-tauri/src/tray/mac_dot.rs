#![expect(unsafe_code)]

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSColor, NSStatusItem};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::ns_string;
use objc2_quartz_core::CALayer;

use crate::runtime::Light;

const DIAMETER: f64 = 7.0;
const RIGHT: f64 = 4.5;
const BOTTOM: f64 = 2.5;

pub fn show(item: &NSStatusItem, light: Light) {
    let Some(button) = MainThreadMarker::new().and_then(|main| item.button(main)) else {
        return;
    };
    button.setWantsLayer(true);
    let Some(layer) = button.layer() else {
        return;
    };
    let dot = existing_dot(&layer).unwrap_or_else(|| add_dot(&layer));
    let color = match light {
        Light::On => NSColor::systemGreenColor(),
        Light::Error => NSColor::systemRedColor(),
        Light::Off | Light::Starting => {
            dot.setHidden(true);
            return;
        }
    };
    let size = button.bounds().size;
    let y = if button.isFlipped() {
        size.height - DIAMETER - BOTTOM
    } else {
        BOTTOM
    };
    dot.setFrame(CGRect::new(
        CGPoint::new(size.width - DIAMETER - RIGHT, y),
        CGSize::new(DIAMETER, DIAMETER),
    ));
    dot.setBackgroundColor(Some(&color.CGColor()));
    dot.setHidden(false);
}

fn existing_dot(layer: &CALayer) -> Option<Retained<CALayer>> {
    let layers = unsafe { layer.sublayers() }?;
    layers
        .iter()
        .find(|layer| layer.name().is_some_and(|name| &*name == dot_name()))
}

fn add_dot(layer: &CALayer) -> Retained<CALayer> {
    let border = NSColor::blackColor().colorWithAlphaComponent(0.35);
    let dot = CALayer::new();
    dot.setName(Some(dot_name()));
    dot.setCornerRadius(DIAMETER / 2.0);
    dot.setBorderWidth(1.0);
    dot.setBorderColor(Some(&border.CGColor()));
    dot.setZPosition(10.0);
    layer.addSublayer(&dot);
    dot
}

fn dot_name() -> &'static objc2_foundation::NSString {
    ns_string!("cheevopresence-dot")
}
