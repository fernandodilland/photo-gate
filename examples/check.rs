//! Checks photos from the command line.
//!
//! ```sh
//! cargo run --release --example check -- *.jpg
//! ```
use photo_gate::Gate;

fn main() {
    let gate = Gate::new();
    for path in std::env::args().skip(1) {
        let report = match image::open(&path) {
            Ok(photo) => gate.check_image(&photo),
            Err(error) => {
                eprintln!("{path}: {error}");
                continue;
            }
        };
        let Some(report) = report else { continue };
        let m = report.metrics();
        let verdict = match report.issues() {
            [] => "ok".to_owned(),
            issues => issues
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", "),
        };
        println!(
            "{path}: {verdict} (blur {:.2}, light {}-{}, blocks {:.2}, side {})",
            m.blur, m.shadows, m.highlights, m.blockiness, m.shortest_side
        );
    }
}
