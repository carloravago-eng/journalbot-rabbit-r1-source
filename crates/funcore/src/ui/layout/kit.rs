use super::deck::DeckLayout;
use super::{HomeSeat, HomeStyle, Layout, Look};
use crate::gfx::Rect;
use crate::gfx::key::Ids;
use crate::ui::corner::CornerStyle;
use crate::ui::gauge::{ClockPlace, Gauge, GaugePlace};
use crate::ui::grid::{Band, Grid};
use crate::ui::list::BOARD_COLUMNS;
use crate::ui::ruler::Ruler;

// Deck's cards with round corners: the eyes alone fill the home's first card, over two rows of tall tiles, and the
// battery shows as dots.
pub(super) struct KitLayout;

const TILE_ROWS: usize = 2;

impl Layout for KitLayout {
    fn look(&self) -> Look {
        let deck = DeckLayout.look();
        Look {
            corner: CornerStyle::Dots,
            home: HomeStyle { seat: HomeSeat::Card, ..deck.home },
            is_rounded: true,
            ..deck
        }
    }

    // Half the room for the eyes' card, the rest for the tiles, two rows on each page.
    fn home_grid(&self, ids: &Ids, ruler: &Ruler, _count: usize) -> Grid {
        let (gap, top) = (ruler.gap, ruler.top_line_height());
        let area = Rect::new(gap, top, ruler.width - 2 * gap, ruler.height - top - gap);
        let eyes = (area.h - gap) / 2;
        let card = Band { items: 1, columns: 1, height: eyes as f32, caption: 0.0 };
        let room = area.h - eyes - gap;
        let tiles = Band::even(usize::MAX, BOARD_COLUMNS, room as f32, gap as f32, TILE_ROWS);
        Grid::with_bands(ids, area, ruler.height, gap, &[card, tiles]).with_pins().with_fill()
    }

    fn place_gauge(&self, ruler: &Ruler, gauge: &Gauge<'_>, at: usize, count: usize) -> GaugePlace {
        DeckLayout.place_gauge(ruler, gauge, at, count)
    }

    fn place_clock(&self, ruler: &Ruler) -> ClockPlace {
        DeckLayout.place_clock(ruler)
    }
}
