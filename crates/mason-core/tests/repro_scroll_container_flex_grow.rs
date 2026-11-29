//! Isolated reproduction for scroll container (`overflow-y: auto|scroll`) + `flex-grow: 1`
//! + `height: auto` collapsing to its intrinsic content height instead of preserving the
//! definite flex-grown height computed by Taffy.
//!
//! Root cause in `crates/mason-core/src/tree.rs`:
//! - `compute_child_layout` clears `inputs.known_dimensions.height` for scroll containers with
//!   `size.height.is_auto()` and saves the definite flex-grown height in `scroll_constraint_y`.
//! - After laying out children, it only clamps downward (`if computed_layout.size.height > constrained_h`),
//!   never restoring `constrained_h` when the content is shorter than the flex-allocated slot.
//! - Raw `taffy::TaffyTree` produces the expected height (`148.0`) and footer position (`y = 184.0`).

use mason_core::style::Overflow;
use taffy::{Display, FlexDirection};
use mason_core::{Dimension, Mason, Point, Size};
use taffy::prelude::{auto, length, percent, AvailableSpace, TaffyTree};

#[test]
fn raw_taffy_scroll_container_flex_grow_preserves_flex_grown_height() {
    let mut taffy: TaffyTree<()> = TaffyTree::new();

    let header = taffy
        .new_leaf(taffy::Style {
            size: Size {
                width: percent(1.0),
                height: length(36.0),
            },
            flex_shrink: 0.0,
            ..Default::default()
        })
        .unwrap();
    let item = taffy
        .new_leaf(taffy::Style {
            size: Size {
                width: percent(1.0),
                height: length(24.0),
            },
            ..Default::default()
        })
        .unwrap();
    let main = taffy
        .new_with_children(
            taffy::Style {
                display: Display::Block,
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_size: Size {
                    width: auto(),
                    height: length(0.0),
                },
                overflow: Point {
                    x: taffy::Overflow::Visible,
                    y: taffy::Overflow::Scroll,
                },
                ..Default::default()
            },
            &[item],
        )
        .unwrap();
    let footer = taffy
        .new_leaf(taffy::Style {
            size: Size {
                width: percent(1.0),
                height: length(36.0),
            },
            flex_shrink: 0.0,
            ..Default::default()
        })
        .unwrap();
    let root = taffy
        .new_with_children(
            taffy::Style {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                size: Size {
                    width: length(300.0),
                    height: length(220.0),
                },
                ..Default::default()
            },
            &[header, main, footer],
        )
        .unwrap();

    taffy
        .compute_layout(
            root,
            Size {
                width: AvailableSpace::Definite(300.0),
                height: AvailableSpace::Definite(220.0),
            },
        )
        .unwrap();

    let main_layout = taffy.layout(main).unwrap();
    let footer_layout = taffy.layout(footer).unwrap();

    // 220 - 36 (header) - 36 (footer) = 148
    assert_eq!(main_layout.size.height, 148.0);
    assert_eq!(footer_layout.location.y, 184.0);
}

fn run_mason_column_scroll_layout(main_display: Display, overflow_y: Overflow) -> (f32, f32) {
    let mut mason = Mason::new();
    let root = mason.create_node();
    let root_id = root.id();
    mason.with_style_mut(root_id, |s| {
        s.set_display(Display::Flex);
        s.set_flex_direction(FlexDirection::Column);
        s.set_size(Size {
            width: Dimension::length(300.0),
            height: Dimension::length(220.0),
        });
    });

    let header = mason.create_node();
    let header_id = header.id();
    mason.with_style_mut(header_id, |s| {
        s.set_size(Size {
            width: Dimension::percent(1.0),
            height: Dimension::length(36.0),
        });
        s.set_flex_shrink(0.0);
    });

    let main = mason.create_node();
    let main_id = main.id();
    mason.with_style_mut(main_id, |s| {
        s.set_display(main_display);
        s.set_flex_grow(1.0);
        s.set_flex_shrink(1.0);
        s.set_min_size(Size {
            width: Dimension::auto(),
            height: Dimension::length(0.0),
        });
        s.set_overflow(Point {
            x: Overflow::Visible,
            y: overflow_y,
        });
    });

    let item = mason.create_node();
    let item_id = item.id();
    mason.with_style_mut(item_id, |s| {
        s.set_size(Size {
            width: Dimension::percent(1.0),
            height: Dimension::length(24.0),
        });
    });
    mason.append_node(main_id, &[item_id]);

    let footer = mason.create_node();
    let footer_id = footer.id();
    mason.with_style_mut(footer_id, |s| {
        s.set_size(Size {
            width: Dimension::percent(1.0),
            height: Dimension::length(36.0),
        });
        s.set_flex_shrink(0.0);
    });

    mason.append_node(root_id, &[header_id, main_id, footer_id]);
    mason.compute_wh(root_id, 300.0, 220.0);

    let main_layout = mason.layout_raw(main_id);
    let footer_layout = mason.layout_raw(footer_id);
    (main_layout.size.height, footer_layout.location.y)
}

#[test]
fn mason_non_scroll_flex_grow_control_works() {
    let (main_h, footer_y) = run_mason_column_scroll_layout(Display::Block, Overflow::Visible);
    assert_eq!(main_h, 148.0);
    assert_eq!(footer_y, 184.0);
}

#[test]
#[should_panic(expected = "main height should remain 148.0, got 24.0")]
fn repro_block_scroll_container_flex_grow_collapses_height_overflow_auto() {
    let (main_h, footer_y) = run_mason_column_scroll_layout(Display::Block, Overflow::Auto);
    assert_eq!(
        main_h, 148.0,
        "main height should remain 148.0, got {main_h:.1} (footer_y={footer_y:.1})"
    );
    assert_eq!(footer_y, 184.0);
}

#[test]
#[should_panic(expected = "main height should remain 148.0, got 24.0")]
fn repro_flex_scroll_container_flex_grow_collapses_height_overflow_scroll() {
    let (main_h, footer_y) = run_mason_column_scroll_layout(Display::Flex, Overflow::Scroll);
    assert_eq!(
        main_h, 148.0,
        "main height should remain 148.0, got {main_h:.1} (footer_y={footer_y:.1})"
    );
    assert_eq!(footer_y, 184.0);
}
