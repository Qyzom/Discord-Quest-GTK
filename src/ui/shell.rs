use adw::prelude::*;

use crate::core::i18n::{self, Lang};

use super::design;

/// Builds the main application `ToolbarView` with a consistent `HeaderBar`
/// (brand label, view switcher, refresh button) and a non-shifting bottom
/// `status_bar` (status label left-aligned with the brand, spinner on the right).
pub fn build_toolbar(
    tab_bar: &impl IsA<gtk::Widget>,
    refresh: &gtk::Button,
    status_label: &gtk::Label,
    spinner: &gtk::Spinner,
    lang: Lang,
    content: &adw::ToastOverlay,
) -> adw::ToolbarView {
    let header = adw::HeaderBar::new();
    let brand = gtk::Label::new(Some("QQuests"));
    brand.add_css_class("heading");
    brand.set_margin_start(design::SPACE_XS);
    header.pack_start(&brand);
    header.set_title_widget(Some(tab_bar));

    refresh.set_tooltip_text(Some(i18n::tooltip_rescan(lang)));
    refresh.add_css_class("flat");
    header.pack_end(refresh);

    status_label.add_css_class("dim-label");
    status_label.add_css_class("caption");
    status_label.set_xalign(0.0);
    status_label.set_hexpand(true);
    status_label.set_ellipsize(gtk::pango::EllipsizeMode::End);
    spinner.set_size_request(16, 16);
    spinner.set_visible(false);

    let status_bar = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(design::SPACE_XS)
        .margin_start(design::SPACE_SM)
        .margin_end(design::SPACE_SM)
        .margin_top(8)
        .margin_bottom(8)
        .build();
    status_bar.append(status_label);
    status_bar.append(spinner);

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.add_bottom_bar(&status_bar);
    toolbar.set_content(Some(content));
    toolbar
}
