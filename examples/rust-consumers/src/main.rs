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

fn egui_frame(ctx: &Context, locale: &str) -> (Vec<String>, [egui::Id; 2]) {
    let input = RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(640.0, 480.0),
        )),
        ..Default::default()
    };
    let mut widget_ids = None;
    let output = ctx.run(input, |ctx| {
        CentralPanel::default().show(ctx, |ui| {
            // Stable action/surface keys must not be derived from translated text.
            let toolbar = ui
                .push_id(("toolbar", "file.save"), |ui| {
                    ui.button(label(locale, "file.save")).id
                })
                .inner;
            let menu = ui
                .push_id(("menu", "file.save"), |ui| {
                    ui.button(label(locale, "file.save")).id
                })
                .inner;
            widget_ids = Some([toolbar, menu]);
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
    (texts, widget_ids.expect("widgets rendered"))
}

#[derive(Resource)]
struct Locale(&'static str);

#[derive(Component)]
struct MessageId(&'static str);

fn refresh_labels(locale: Res<Locale>, mut labels: Query<(&MessageId, &mut Text)>) {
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
        .spawn((MessageId("file.save"), Text::new("")))
        .id();
    let status_entity = app
        .world_mut()
        .spawn((MessageId("status.saved"), Text::new("")))
        .id();
    app.add_systems(Update, refresh_labels);

    let mut widget_identity = None;
    for (locale, save, status) in [
        ("en", "Save", "Saved scene.png"),
        ("fr", "Enregistrer", "scene.png enregistré"),
        ("fr-ca", "Enregistrer", "scene.png enregistré"),
        ("es-mx", "Save", "Saved scene.png"),
    ] {
        // Real egui layout: inspect labels in emitted paint shapes, rather than
        // merely checking the generated lookup function.
        let (painted, ids) = egui_frame(&ctx, locale);
        assert_ne!(ids[0], ids[1], "same-caption action instances collided");
        assert_eq!(*widget_identity.get_or_insert(ids), ids);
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
        assert_eq!(app.world().get::<Text>(save_entity).unwrap().0, save);
        assert_eq!(app.world().get::<Text>(status_entity).unwrap().0, status);
        assert_eq!(
            app.world().get::<MessageId>(save_entity).unwrap().0,
            "file.save"
        );
        assert_eq!(
            app.world().get::<MessageId>(status_entity).unwrap().0,
            "status.saved"
        );
        assert_eq!(generated::lookup(locale, "unknown.message"), None);
        println!("{locale}: egui paint labels and Bevy UI Text values passed");
    }
}
