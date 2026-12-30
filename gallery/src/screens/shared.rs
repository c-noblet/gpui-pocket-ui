//! The shared components.

use gpui::{Div, div, prelude::*, px};
use gpui_pocket_ui::icon::CHECK;
use gpui_pocket_ui::material::{Avatar, AvatarStatus, Bone, Card, Skeleton, StatCard, Trend};

use crate::common::{column, section_label};

/// The page.
pub fn render() -> Div {
    column()
        .child(section_label("Avatars"))
        .child(avatars())
        .child(section_label("Stat cards"))
        .child(stat_cards())
        .child(section_label("Skeleton loaders"))
        .child(
            Skeleton::new("skeleton", "Loading the messages")
                .row(Bone::Circle(40.0), [0.6, 0.4])
                .bone(Bone::Line(1.0))
                .bone(Bone::Line(0.75))
                .bone(Bone::Block(80.0)),
        )
}

fn avatars() -> Div {
    let people = [
        ("jane", "Jane Doe", "JD", AvatarStatus::Active, "Online"),
        ("arno", "Arno Roy", "AR", AvatarStatus::Away, "Away"),
        ("tao", "Tao Xu", "TX", AvatarStatus::Busy, "Busy"),
        ("kim", "Kim Lee", "KL", AvatarStatus::Offline, "Offline"),
    ];
    let group = ["Ada", "Bob", "Cyd"].map(|name| {
        let initial = name.get(..1).unwrap_or_default();
        div()
            .mr(px(-8.0))
            .child(Avatar::new(name, name).initials(initial).ring())
    });

    column()
        .child(div().flex().flex_wrap().gap_3().children(people.map(
            |(id, name, initials, status, word)| {
                Avatar::new(id, name)
                    .initials(initials)
                    .status(status, word)
            },
        )))
        .child(
            div()
                .flex()
                .items_center()
                .children(group)
                .child(Avatar::new("done", "Reviewed").icon(CHECK).size(56.0)),
        )
        .child(carded_avatars())
}

/// Avatars in a card: their rings take the colour of the card.
fn carded_avatars() -> Card {
    let group = ["Dee", "Eli"].map(|name| {
        let initial = name.get(..1).unwrap_or_default();
        div().mr(px(-8.0)).child(
            Avatar::new(name, name)
                .initials(initial)
                .ring()
                .fill(|colors| colors.surface_container_highest),
        )
    });
    Card::new("avatar-card", "Avatars in a card").child(div().flex().items_center().children(group))
}

fn stat_cards() -> Div {
    let cell = |card: StatCard| div().flex_1().min_w(px(140.0)).child(card);
    div()
        .flex()
        .flex_wrap()
        .gap_3()
        .child(cell(
            StatCard::new("users", "Users", "1,200").trend("Up 12 %", Trend::Up),
        ))
        .child(cell(
            StatCard::new("orders", "Orders", "328").trend("Down 3 %", Trend::Down),
        ))
        .child(cell(
            StatCard::new("rating", "Rating", "4.9")
                .trend("Unchanged", Trend::Steady)
                .on_click(|_, _, _| {}),
        ))
}
