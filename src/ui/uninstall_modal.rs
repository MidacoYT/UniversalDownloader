//! Styled, input-blocking uninstall dialogs.
use super::{Action, icons, theme, widgets};
use crate::library::{LibraryEntry, UninstallProgress};
use eframe::egui::{self, Color32, RichText};

fn frame() -> egui::Frame {
    egui::Frame::new()
        .fill(theme::BG_MODAL)
        .stroke(egui::Stroke::new(1.0, theme::BORDER_STRONG))
        .corner_radius(14)
        .inner_margin(egui::Margin::same(28))
        .shadow(egui::epaint::Shadow {
            offset: [0, 12],
            blur: 42,
            spread: 0,
            color: Color32::from_black_alpha(180),
        })
}

fn heading(ui: &mut egui::Ui, title: &str, name: &str) {
    ui.horizontal(|ui| {
        egui::Frame::new()
            .fill(theme::DANGER.linear_multiply(0.15))
            .corner_radius(12)
            .inner_margin(egui::Margin::same(13))
            .show(ui, |ui| {
                ui.add(icons::trash(24.0).tint(theme::DANGER));
            });
        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.label(
                RichText::new(title)
                    .size(22.0)
                    .strong()
                    .color(theme::TEXT_TITLE),
            );
            ui.add(egui::Label::new(widgets::muted(name, 13.0)).wrap());
        });
    });
}

pub fn show(ctx: &egui::Context, entry: &LibraryEntry, out: &mut Vec<Action>) {
    let mut confirm = false;
    let mut dismiss = false;
    let response = egui::Modal::new(egui::Id::new("uninstall_confirmation"))
        .frame(frame()).backdrop_color(Color32::from_black_alpha(170))
        .show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 88.0).clamp(240.0, 460.0));
            heading(ui, "Uninstall game?", &entry.name);
            ui.add_space(22.0);
            ui.label(widgets::muted("This will permanently delete the game files and remove its Windows registration and desktop shortcuts.", 13.0));
            ui.add_space(16.0);
            egui::Frame::new().fill(theme::BG_CARD).corner_radius(8)
                .inner_margin(egui::Margin::same(14)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("INSTALL LOCATION").size(10.0).strong().color(theme::TEXT_SUBTLE));
                    ui.add_space(4.0);
                    ui.add(egui::Label::new(widgets::muted(entry.path.display().to_string(), 12.0)).wrap());
                    ui.add_space(8.0);
                    ui.label(RichText::new(format!("{} on disk", crate::util::format_size(entry.bytes))).size(12.0).color(theme::TEXT_TITLE));
                });
            ui.add_space(24.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                confirm = ui.add(egui::Button::new(RichText::new("Uninstall").strong().color(Color32::WHITE))
                    .fill(theme::DANGER).stroke(egui::Stroke::NONE).corner_radius(8)
                    .min_size(egui::vec2(126.0, 40.0))).clicked();
                dismiss = ui.add(egui::Button::new("Keep game").fill(theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER)).corner_radius(8)
                    .min_size(egui::vec2(112.0, 40.0))).clicked();
            });
        });
    if confirm {
        out.push(Action::ConfirmUninstall);
    } else if dismiss || response.should_close() {
        out.push(Action::DismissUninstall);
    }
}

pub fn show_progress(ctx: &egui::Context, progress: &UninstallProgress) {
    egui::Modal::new(egui::Id::new("uninstall_progress"))
        .frame(frame())
        .backdrop_color(Color32::from_black_alpha(170))
        .show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 88.0).clamp(240.0, 460.0));
            heading(ui, "Uninstalling game", &progress.name);
            ui.add_space(22.0);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(widgets::muted(&progress.stage, 12.0));
            });
            ui.add_space(14.0);
            let fraction = progress.fraction.map(|value| value.clamp(0.0, 1.0));
            ui.add(
                egui::ProgressBar::new(fraction.unwrap_or(0.0))
                    .desired_width(ui.available_width())
                    .desired_height(6.0)
                    .corner_radius(3)
                    .fill(theme::DANGER)
                    .animate(fraction.is_none()),
            );
            ui.add_space(8.0);
            if let Some(fraction) = fraction {
                ui.label(widgets::muted(
                    format!("{:.0}% complete", fraction * 100.0),
                    11.0,
                ));
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        });
}
