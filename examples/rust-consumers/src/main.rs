//! Executable integration fixture; no native window or GPU is required.
use bevy::prelude::*;
use egui::{epaint::Shape, CentralPanel, Context, RawInput};

mod generated {
    include!("../generated/messages.rs");
}

fn label(locale: &str, id: &str) -> &'static str {
    generated::lookup(locale, id).expect("known stable message ID")
}

fn saved(locale: &str, filename: &str) -> String {
    label(locale, "status.saved").replace("{name}", filename)
}

fn egui_frame(ctx: &Context, locale: &str) -> Vec<String> {
    let input = RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(640.0, 480.0),
        )),
        ..Default::default()
    };
    let output = ctx.run(input, |ctx| {
        CentralPanel::default().show(ctx, |ui| {
            ui.label(label(locale, "file.save"));
            ui.label(saved(locale, "scene.png"));
        });
    });
    fn collect(shape: &Shape, texts: &mut Vec<String>) {
        match shape {
            Shape::Text(text) => texts.push(text.galley.job.text.clone()),
            Shape::Vec(shapes) => {
                for shape in shapes {
                    collect(shape, texts);
                }
            }
            _ => {}
        }
    }
    let mut texts = Vec::new();
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut texts);
    }
    texts
}

#[derive(Resource)]
struct Locale(&'static str);

#[derive(Component)]
struct MessageId(&'static str);

#[derive(Component)]
struct Label(String);

fn refresh_labels(locale: Res<Locale>, mut labels: Query<(&MessageId, &mut Label)>) {
    for (id, mut display) in &mut labels {
        display.0 = match id.0 {
            "status.saved" => saved(locale.0, "scene.png"),
            stable_id => label(locale.0, stable_id).to_owned(),
        };
    }
}

fn main() {
    let ctx = Context::default();
    let mut app = App::new();
    app.insert_resource(Locale("en"));
    let save_entity = app
        .world_mut()
        .spawn((MessageId("file.save"), Label(String::new())))
        .id();
    let status_entity = app
        .world_mut()
        .spawn((MessageId("status.saved"), Label(String::new())))
        .id();
    app.add_systems(Update, refresh_labels);

    for (locale, save, status) in [
        ("en", "Save", "Saved scene.png"),
        ("fr", "Enregistrer", "scene.png enregistré"),
        ("fr-ca", "Enregistrer", "scene.png enregistré"),
        ("es-mx", "Save", "Saved scene.png"),
    ] {
        // Real egui layout: inspect labels in emitted paint shapes, rather than
        // merely checking the generated lookup function.
        let painted = egui_frame(&ctx, locale);
        assert!(
            painted.iter().any(|text| text == save),
            "{locale}: {painted:?}"
        );
        assert!(
            painted.iter().any(|text| text == status),
            "{locale}: {painted:?}"
        );

        // Real Bevy App schedules and runs a system; the same entity and
        // stable ID survive each locale switch.
        app.world_mut().resource_mut::<Locale>().0 = locale;
        app.update();
        assert_eq!(app.world().get::<Label>(save_entity).unwrap().0, save);
        assert_eq!(app.world().get::<Label>(status_entity).unwrap().0, status);
        assert_eq!(
            app.world().get::<MessageId>(save_entity).unwrap().0,
            "file.save"
        );
        assert_eq!(
            app.world().get::<MessageId>(status_entity).unwrap().0,
            "status.saved"
        );
        assert_eq!(generated::lookup(locale, "unknown.message"), None);
        println!("{locale}: egui paint labels and Bevy ECS values passed");
    }
}
