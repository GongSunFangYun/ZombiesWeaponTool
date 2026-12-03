use super::app::{
    App, BANNER, BLOCK_ROWS, LEFT_ROWS, OPS_ROWS, QUICK_ROWS, RIGHT_ROWS, TOP_BAR_PREFIX,
    TOP_BAR_URL,
};
use crate::core::lang::tr;
use ratatui::{
    Frame,
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Paragraph, Widget, Wrap},
};
use std::sync::atomic::Ordering;

const WIDE_W: u16 = 118;
const NARROW_W: u16 = 74;

const BANNER_H: u16 = 9;
const KEYS_H: u16 = 4;
const ORDER_H: u16 = 3;
const TIMING_H: u16 = 4;
const ASSIST_H: u16 = 10;
const OPS_H: u16 = 3;
const STATUS_H: u16 = 1;

const WIDE_MAIN_H: u16 = KEYS_H + ORDER_H + TIMING_H;
const NARROW_MAIN_H: u16 = KEYS_H + ORDER_H + TIMING_H + ASSIST_H;

fn rows_to_lines(rows: &[&[usize]], app: &App) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    for row in rows {
        let mut spans: Vec<Span> = Vec::new();
        for &fi in *row {
            spans.push(app.field_span(fi));
            spans.push(Span::raw("    "));
        }
        if !spans.is_empty() {
            spans.pop();
        }
        lines.push(Line::from(spans));
    }
    lines
}

fn put<W: Widget>(buf: &mut Buffer, w: W, r: Rect) {
    w.render(r, buf);
}

fn banner_width() -> u16 {
    BANNER.iter().map(|r| r.chars().count()).max().unwrap_or(0) as u16 + 2
}

pub(super) fn ui(f: &mut Frame, app: &App) {
    app.top_link.set(None);
    let area = f.area();
    if area.width == 0 || area.height == 0 {
        return;
    }

    let wide = area.width >= WIDE_W;
    let main_h = if wide { WIDE_MAIN_H } else { NARROW_MAIN_H };
    let base_h = main_h + OPS_H + STATUS_H;
    let show_banner = area.height >= base_h + BANNER_H && area.width >= banner_width();
    let nat_w = if wide { WIDE_W } else { NARROW_W };
    let nat_h = base_h + if show_banner { BANNER_H } else { 0 };

    let canvas = Rect::new(0, 0, area.width.max(nat_w), area.height.max(nat_h));
    let mut buf = Buffer::empty(canvas);
    draw_main(&mut buf, canvas, app, wide, show_banner);

    let (mut ox, mut oy) = app.view_scroll.get();
    if let Some((x0, x1, y)) = find_focus(&buf, canvas) {
        ox = follow(ox, x0, x1, area.width, canvas.width);
        oy = follow(oy, y, y, area.height, canvas.height);
    }
    ox = ox.min(canvas.width - area.width);
    oy = oy.min(canvas.height - area.height);
    app.view_scroll.set((ox, oy));

    if show_banner {
        let link_x = 1 + TOP_BAR_PREFIX.chars().count() as u16;
        let link_y = 7;
        let link_width = TOP_BAR_URL.chars().count() as u16;
        if link_x >= ox
            && link_y >= oy
            && link_x + link_width <= ox + area.width
            && link_y < oy + area.height
        {
            app.top_link.set(Some(Rect::new(
                area.x + link_x - ox,
                area.y + link_y - oy,
                link_width,
                1,
            )));
        }
    }

    let out = f.buffer_mut();
    for dy in 0..area.height {
        for dx in 0..area.width {
            out[(area.x + dx, area.y + dy)] = buf[(ox + dx, oy + dy)].clone();
        }
    }
}

fn find_focus(buf: &Buffer, canvas: Rect) -> Option<(u16, u16, u16)> {
    for y in 0..canvas.height {
        for x in 0..canvas.width {
            if buf[(x, y)].bg == Color::Blue {
                let mut x1 = x;
                while x1 + 1 < canvas.width && buf[(x1 + 1, y)].bg == Color::Blue {
                    x1 += 1;
                }
                return Some((x, x1, y));
            }
        }
    }
    None
}

fn follow(off: u16, lo: u16, hi: u16, view: u16, total: u16) -> u16 {
    if total <= view {
        return 0;
    }
    let max_off = total - view;
    let lo = lo.saturating_sub(1);
    let hi = hi.saturating_add(2).min(total);
    let mut off = off.min(max_off);
    if hi <= view {
        off = 0;
    } else if hi - lo > view || lo < off {
        off = lo;
    } else if hi > off + view {
        off = hi - view;
    }
    off.min(max_off)
}

fn draw_main(buf: &mut Buffer, canvas: Rect, app: &App, wide: bool, show_banner: bool) {
    let main_h = if wide { WIDE_MAIN_H } else { NARROW_MAIN_H };
    let mut cons: Vec<Constraint> = Vec::new();
    if show_banner {
        cons.push(Constraint::Length(BANNER_H));
    }
    cons.push(Constraint::Length(main_h));
    cons.push(Constraint::Length(OPS_H));
    cons.push(Constraint::Min(STATUS_H));
    let rows = Layout::vertical(cons).split(canvas);
    let base = usize::from(show_banner);
    let main_r = rows[base];
    let ops_r = rows[base + 1];
    let status_r = rows[base + 2];

    let (keys_r, order_r, timing_r, assist_r) = if wide {
        let cols = Layout::horizontal([Constraint::Min(70), Constraint::Length(48)]).split(main_r);
        let left = Layout::vertical([
            Constraint::Length(KEYS_H),
            Constraint::Length(ORDER_H),
            Constraint::Min(TIMING_H),
        ])
        .split(cols[0]);
        (left[0], left[1], left[2], cols[1])
    } else {
        let s = Layout::vertical([
            Constraint::Length(KEYS_H),
            Constraint::Length(ORDER_H),
            Constraint::Length(TIMING_H),
            Constraint::Min(ASSIST_H),
        ])
        .split(main_r);
        (s[0], s[1], s[2], s[3])
    };

    if show_banner {
        const GRADIENT: [Color; 6] = [
            Color::Green,
            Color::Green,
            Color::Cyan,
            Color::Cyan,
            Color::Blue,
            Color::Blue,
        ];
        let mut banner_lines: Vec<Line> = Vec::new();
        for (i, row) in BANNER.iter().enumerate() {
            banner_lines.push(Line::styled(*row, Style::default().fg(GRADIENT[i])));
        }
        banner_lines.push(Line::from(vec![
            Span::styled(TOP_BAR_PREFIX, Style::default().fg(Color::DarkGray)),
            Span::styled(
                TOP_BAR_URL,
                Style::default()
                    .fg(Color::DarkGray)
                    .add_modifier(Modifier::UNDERLINED),
            ),
        ]));
        put(
            buf,
            Paragraph::new(banner_lines).block(Block::bordered()),
            rows[0],
        );
    }

    put(
        buf,
        Paragraph::new(rows_to_lines(&LEFT_ROWS[0..2], app))
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(tr("zwt.mainpage.section.key_bindings"))),
        keys_r,
    );

    put(
        buf,
        Paragraph::new(rows_to_lines(&LEFT_ROWS[2..3], app))
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(tr("zwt.mainpage.section.execution_order"))),
        order_r,
    );

    put(
        buf,
        Paragraph::new(rows_to_lines(&LEFT_ROWS[3..5], app))
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(tr("zwt.mainpage.section.timing"))),
        timing_r,
    );

    let mut assist_lines = rows_to_lines(&RIGHT_ROWS[BLOCK_ROWS], app);
    assist_lines.push(Line::styled(
        "─".repeat(assist_r.width.saturating_sub(2) as usize),
        Style::default().fg(Color::DarkGray),
    ));
    assist_lines.extend(rows_to_lines(&RIGHT_ROWS[QUICK_ROWS], app));
    put(
        buf,
        Paragraph::new(assist_lines)
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(tr("zwt.mainpage.section.assist"))),
        assist_r,
    );

    put(
        buf,
        Paragraph::new(rows_to_lines(&OPS_ROWS, app))
            .block(Block::bordered().title(tr("zwt.mainpage.section.operations"))),
        ops_r,
    );

    let running = app.engine.running();
    let blocking = app.blocked.load(Ordering::SeqCst);
    let quick_attack = app.engine.quick_attack_active();
    let dim = Style::default().fg(Color::DarkGray);
    let hi = Style::default()
        .fg(Color::Green)
        .add_modifier(Modifier::BOLD);
    let (state, state_color) = if blocking {
        ("zwt.status.blocking", Color::Yellow)
    } else if quick_attack {
        ("zwt.status.quick_attack", Color::Blue)
    } else if running {
        ("zwt.status.running", Color::Green)
    } else {
        ("zwt.status.stopped", Color::Red)
    };
    let mut status: Vec<Span> = vec![Span::styled(
        tr(state).to_string(),
        Style::default()
            .fg(state_color)
            .add_modifier(Modifier::BOLD),
    )];
    if app.router_files.is_empty() {
        let name = app
            .config_source
            .as_ref()
            .and_then(|p| p.file_name().map(|s| s.to_string_lossy().into_owned()))
            .unwrap_or_else(|| tr("zwt.common.default_config").to_string());
        status.push(Span::styled(tr("zwt.status.config"), dim));
        status.push(Span::styled(name, Style::default().fg(Color::White)));
    } else {
        status.push(Span::styled(tr("zwt.status.preset"), dim));
        for (i, entry) in app.router_files.iter().enumerate() {
            if i > 0 {
                status.push(Span::styled(" | ", dim));
            }
            let name = entry
                .path
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| entry.path.display().to_string());
            let style = if !entry.valid {
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
            } else if i == app.router_index {
                hi
            } else {
                dim
            };
            status.push(Span::styled(name, style));
        }
    }
    put(
        buf,
        Paragraph::new(Line::from(status)).wrap(Wrap { trim: false }),
        status_r,
    );
}
