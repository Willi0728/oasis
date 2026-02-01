//TODO remove after testing
use crate::geometry::RotationMatrix;

// Imports for native apps (macOS, Linux, etc)
#[cfg(not(target_arch = "wasm32"))]
use eframe::NativeOptions;

// Imports for the web app
#[cfg(target_arch = "wasm32")]
use eframe::wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use eframe::web_sys;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen_futures::wasm_bindgen;

mod geometry;
mod gui;
mod numbers;
mod peers;
mod projector;

/// Native app start.
#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    // TODO region testing

    // TODO endregion
    let options = NativeOptions::default(); // These options are customizable

    // Runs the App in [crate::gui]
    eframe::run_native(
        "Project", // TODO Title of the app. Also where the settings are stored.
        options,   // Our previously defined default options
        Box::new(|cc| Ok(Box::new(gui::App::new(cc)))),
        // A wrapper wrapping a function returning a wrapped app
    )
}
/// Standard entry point of the program; does nothing but satisfy the compiler
#[cfg(target_arch = "wasm32")]
fn main() {}
/// Real entry point of the program
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)] // This marks the entry point
fn start() {
    // Start the logger
    eframe::WebLogger::init(log::LevelFilter::Debug).ok();
    // Get the screen
    let window = web_sys::window().expect("no global `window` exists");
    // Get the document from the screen
    let document = window.document().expect("should have a document on window");
    // get the drawing canvas from the screen
    let canvas = document
        .get_element_by_id("canvas")
        .expect("failed to find canvas element") // Crash if it can't find one (one is guaranteed to exist because of index.html)
        .dyn_into::<web_sys::HtmlCanvasElement>() // Turn it into a canvas
        .expect("element is not a canvas"); // Crash if it isn't a canvas (again, guranteed to be)

    // Spawning the app
    wasm_bindgen_futures::spawn_local(async {
        // Creates a new Web runner for the app
        eframe::WebRunner::new()
            .start(
                canvas,                        // drawing on the canvas
                eframe::WebOptions::default(), // using the default options for the web
                Box::new(|cc| Ok(Box::new(gui::App::new(cc)))),
                // A wrapper wrapping a function returning a wrapped app
            )
            .await // wait for it to start
            .expect("failed to start eframe"); // and crash if it can't
    });
}
