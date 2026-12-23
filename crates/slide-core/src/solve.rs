//! ไล่ทุกทางที่ไถลได้จากจุดเริ่ม แล้วหาทางสั้นที่สุดที่รอดไปถึงปลา
//!
//! สภาพหนึ่งคือช่องที่ยืนกับหัวใจที่เหลือ ช่องเดียวกันแต่หัวใจไม่เท่ากันนับเป็นคนละสภาพ

use crate::board::{Board, Dir, HEARTS};

/// จุดหยุดหนึ่งจุดที่ไปถึงได้แบบยังรอด
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stop {
    /// ช่องที่หยุด
    pub cell: usize,
    /// หัวใจที่เหลือตอนมาถึง
    pub hearts: u32,
    /// กดกี่ครั้งจากจุดเริ่มถึงจะมาถึง
    pub depth: u32,
    /// มาจากช่องไหน · จุดเริ่มเป็นช่องตัวเอง
    pub from: usize,
}

/// ผลการไล่ทั้งด่าน
#[derive(Clone, Debug)]
pub struct Report {
    /// จุดหยุดทุกสภาพตามลำดับที่เจอ วงใกล้ก่อนวงไกล
    pub stops: Vec<Stop>,
    cells: usize,
    to_goal: Vec<Option<u32>>,
    /// จำนวนสภาพที่ยังรอดแต่ไม่มีทางถึงปลาอีก
    pub traps: usize,
    /// จำนวนทิศที่กดแล้วตกน้ำ นับจากทุกจุดหยุด
    pub drownings: usize,
    /// จำนวนทิศที่กดแล้วโดนหนาม นับจากทุกจุดหยุด
    pub stings: usize,
}

impl Report {
    fn slot(cells: usize, cell: usize, hearts: u32) -> Option<usize> {
        let level = hearts.checked_sub(1)? as usize;
        (cell < cells && hearts <= HEARTS).then_some(level * cells + cell)
    }

    /// ต้องกดอีกกี่ครั้งถึงปลา · `None` คือไปไม่ถึงแบบรอด หรือไม่เคยมาถึงสภาพนี้
    #[must_use]
    pub fn to_goal(&self, cell: usize, hearts: u32) -> Option<u32> {
        let slot = Self::slot(self.cells, cell, hearts)?;
        self.to_goal.get(slot).copied().flatten()
    }
}

/// ทางเข้าของทุกสภาพ เก็บเป็นโซ่ในรายการเดียว สุ่มทีละหมื่นด่านจะได้ไม่จองหน่วยความจำถี่
struct Arrivals {
    last: Vec<Option<usize>>,
    links: Vec<(usize, Option<usize>)>,
}

impl Arrivals {
    fn new(states: usize) -> Self {
        Self {
            last: vec![None; states],
            links: Vec::with_capacity(states),
        }
    }

    fn add(&mut self, to: usize, from: usize) {
        if let Some(last) = self.last.get_mut(to) {
            let link = self.links.len();
            self.links.push((from, *last));
            *last = Some(link);
        }
    }

    fn of(&self, state: usize) -> impl Iterator<Item = usize> + '_ {
        let mut at = self.last.get(state).copied().flatten();
        std::iter::from_fn(move || {
            let &(from, before) = self.links.get(at?)?;
            at = before;
            Some(from)
        })
    }
}

/// ไล่ทั้งด่าน เริ่มด้วยหัวใจเต็ม
#[must_use]
pub fn explore(board: &Board) -> Report {
    explore_with(board, HEARTS)
}

/// ไล่ทั้งด่านโดยเริ่มด้วยหัวใจ `hearts` ดวง · กระดานที่มีแต่หินใช้ดวงเดียวพอ เร็วกว่าสามเท่า
#[must_use]
pub fn explore_with(board: &Board, hearts: u32) -> Report {
    let cells = board.cells();
    let hearts = hearts.clamp(1, HEARTS);
    let states = cells * hearts as usize;
    let mut seen = vec![false; states];
    let mut came_from = Arrivals::new(states);
    let mut stops = Vec::new();
    let (mut drownings, mut stings) = (0, 0);

    if let Some(slot) = Report::slot(cells, board.start, hearts)
        && let Some(first) = seen.get_mut(slot)
    {
        *first = true;
        stops.push(Stop {
            cell: board.start,
            hearts,
            depth: 0,
            from: board.start,
        });
    }

    let mut at = 0;
    while let Some(&stop) = stops.get(at) {
        at += 1;
        let Some(here) = Report::slot(cells, stop.cell, stop.hearts) else {
            continue;
        };
        if stop.cell == board.goal {
            continue;
        }
        for dir in Dir::ALL {
            let run = board.slide(stop.cell, dir, stop.hearts);
            drownings += usize::from(run.sunk);
            stings += usize::from(run.hearts < stop.hearts);
            if run.end == stop.cell || !run.alive() {
                continue;
            }
            let Some(slot) = Report::slot(cells, run.end, run.hearts) else {
                continue;
            };
            came_from.add(slot, here);
            if let Some(known) = seen.get_mut(slot)
                && !*known
            {
                *known = true;
                stops.push(Stop {
                    cell: run.end,
                    hearts: run.hearts,
                    depth: stop.depth + 1,
                    from: stop.cell,
                });
            }
        }
    }

    let goals = (1..=hearts)
        .filter_map(|h| Report::slot(cells, board.goal, h))
        .filter(|&s| seen.get(s).copied().unwrap_or(false))
        .collect();
    let to_goal = walk_back(goals, &came_from);
    Report {
        traps: stops.len() - to_goal.iter().flatten().count(),
        stops,
        cells,
        to_goal,
        drownings,
        stings,
    }
}

/// เดินย้อนจากปลากลับไปทุกสภาพที่มาถึงปลาได้
fn walk_back(goals: Vec<usize>, came_from: &Arrivals) -> Vec<Option<u32>> {
    let mut to_goal = vec![None; came_from.last.len()];
    let mut ring = goals;
    let mut steps = 0;
    while !ring.is_empty() {
        let mut wider = Vec::new();
        for state in ring {
            if let Some(slot) = to_goal.get_mut(state)
                && slot.is_none()
            {
                *slot = Some(steps);
                wider.extend(came_from.of(state));
            }
        }
        steps += 1;
        ring = wider;
    }
    to_goal
}

/// ทิศที่ควรกดต่อตามทางสั้นที่สุด · เท่ากันเอาทางที่เหลือหัวใจมากกว่า
#[must_use]
pub fn best_dir(board: &Board, report: &Report, cell: usize, hearts: u32) -> Option<Dir> {
    let left = report.to_goal(cell, hearts)?.checked_sub(1)?;
    let mut best: Option<(u32, Dir)> = None;
    for dir in Dir::ALL {
        let run = board.slide(cell, dir, hearts);
        if run.alive()
            && run.end != cell
            && report.to_goal(run.end, run.hearts) == Some(left)
            && best.is_none_or(|(h, _)| run.hearts > h)
        {
            best = Some((run.hearts, dir));
        }
    }
    best.map(|(_, dir)| dir)
}

/// ทางสั้นที่สุดจากจุดเริ่มถึงปลา รวมจุดเริ่ม แต่ละจุดคือช่องกับหัวใจที่เหลือ
#[must_use]
pub fn best_path(board: &Board, report: &Report) -> Vec<(usize, u32)> {
    let (mut cell, mut hearts) = (board.start, HEARTS);
    if report.to_goal(cell, hearts).is_none() {
        return Vec::new();
    }
    let mut path = vec![(cell, hearts)];
    while let Some(dir) = best_dir(board, report, cell, hearts) {
        let run = board.slide(cell, dir, hearts);
        (cell, hearts) = (run.end, run.hearts);
        path.push((cell, hearts));
    }
    path
}

/// ความลวงของทางสั้นที่สุด ทิศที่ไม่ได้พาใกล้ปลานับหนึ่ง ทิศที่กดแล้วตายนับสอง
#[must_use]
pub fn decoys(board: &Board, report: &Report, path: &[(usize, u32)]) -> u32 {
    let mut total = 0;
    for &(cell, hearts) in path {
        let Some(left) = report.to_goal(cell, hearts).filter(|&l| l > 0) else {
            continue;
        };
        for dir in Dir::ALL {
            let run = board.slide(cell, dir, hearts);
            if run.end == cell {
                continue;
            }
            if !run.alive() {
                total += 2;
            } else if report
                .to_goal(run.end, run.hearts)
                .is_none_or(|e| e >= left)
            {
                total += 1;
            }
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::from_picture;

    /// ด่านที่วาดให้ดูในแชทวันแรก เฉลย 5 ครั้ง ขึ้น ขวา ลง ขวา ลง
    const FIRST: [&str; 7] = [
        "....#..", ".......", ".......", "...#..E", "....#..", "...#..#", "S.##...",
    ];

    fn cells(path: &[(usize, u32)]) -> Vec<usize> {
        path.iter().map(|p| p.0).collect()
    }

    #[test]
    fn finds_the_known_answer() {
        let b = from_picture(&FIRST);
        let r = explore(&b);
        assert_eq!(r.to_goal(b.start, HEARTS), Some(5));
        assert_eq!(cells(&best_path(&b, &r)), vec![42, 0, 3, 17, 20, 27]);
        assert_eq!((r.drownings, r.stings), (0, 0));
    }

    #[test]
    fn a_hole_on_the_way_forces_another_route() {
        let mut rows = FIRST;
        rows[1] = "...O...";
        let b = from_picture(&rows);
        let r = explore(&b);
        assert!(r.drownings > 0);
        let path = best_path(&b, &r);
        assert_ne!(cells(&path), vec![42, 0, 3, 17, 20, 27]);
        assert!(path.is_empty() || path.last().map(|p| p.0) == Some(b.goal));
    }

    #[test]
    fn spikes_may_be_a_shortcut_and_the_path_says_what_it_cost() {
        let b = from_picture(&["S^^E", "....", "....", "...."]);
        let r = explore(&b);
        assert_eq!(best_path(&b, &r), vec![(0, 3), (3, 1)]);
        let b = from_picture(&["S^^^E", ".....", ".....", ".....", "....."]);
        let r = explore(&b);
        assert!(
            r.to_goal(b.start, HEARTS).is_some_and(|n| n > 1),
            "ตรงไปตายพอดี"
        );
    }

    #[test]
    fn depth_never_goes_down() {
        let r = explore(&from_picture(&FIRST));
        assert!(r.stops.windows(2).all(|w| w[0].depth <= w[1].depth));
    }

    #[test]
    fn an_unreachable_fish_has_no_answer() {
        let b = from_picture(&["S...", "....", ".E..", "...."]);
        let r = explore(&b);
        assert_eq!(r.to_goal(b.start, HEARTS), None);
        assert!(best_path(&b, &r).is_empty());
        assert_eq!(best_dir(&b, &r, b.start, HEARTS), None);
        assert_eq!(r.traps, r.stops.len());
        assert_eq!(r.to_goal(b.start, 0), None);
        assert_eq!(r.to_goal(b.start, 9), None);
    }
}
