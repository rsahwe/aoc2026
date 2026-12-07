use std::{
    collections::HashMap,
    str::FromStr,
};

use anyhow::Context;
use z3::{Solver, ast::Real};

#[derive(Clone, Debug, Hash)]
enum Position {
    At(String, (isize, isize)),
    Between(String, String, String, Option<(isize, isize)>),
    From(String, String, (isize, isize), Option<(isize, isize)>),
}

impl FromStr for Position {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (name, rest) = s.split_once(" is ").context("Malformed Position line!")?;

        match rest.as_bytes()[0] {
            b'a' => {
                let pos = rest
                    .split_once("at ")
                    .context("Malformed Position line!")?
                    .1;
                let (x, y) = pos.split_once(",").context("Malformed Position line!")?;

                Ok(Position::At(name.to_owned(), (x.parse()?, y.parse()?)))
            }
            b'b' => {
                let both = rest
                    .split_once("between ")
                    .context("Malformed Position line!")?
                    .1;
                let (a, b) = both
                    .split_once(" and ")
                    .context("Malformed Position line!")?;

                Ok(Position::Between(
                    name.to_owned(),
                    a.to_owned(),
                    b.to_owned(),
                    None,
                ))
            }
            _ => {
                let (pos, o) = rest
                    .split_once(" from ")
                    .context("Malformed Position line!")?;
                let (xo, yo) = pos.split_once(",").context("Malformed Position line!")?;

                Ok(Position::From(
                    name.to_owned(),
                    o.to_owned(),
                    (xo.parse()?, yo.parse()?),
                    None,
                ))
            }
        }
    }
}

impl Position {
    fn clone_name(&self) -> String {
        match self {
            Position::At(n, _) => n,
            Position::Between(n, _, _, _) => n,
            Position::From(n, _, _, _) => n,
        }
        .clone()
    }

    fn resolve(this: String, map: &mut HashMap<String, Self>) -> (isize, isize) {
        match map.get(&this).context(this.clone()).unwrap() {
            Position::At(_, p) => *p,
            Position::Between(_, f, t, p) => match p {
                Some(p) => *p,
                None => {
                    let f = f.clone();
                    let t = t.clone();
                    let f = Self::resolve(f, map);
                    let t = Self::resolve(t, map);
                    let p = ((t.0 + f.0) / 2, (t.1 + f.1) / 2);
                    match map.get_mut(&this).unwrap() {
                        Position::Between(_, _, _, po) => po.replace(p),
                        _ => unreachable!(),
                    };
                    p
                }
            },
            Position::From(_, f, o, p) => match p {
                Some(p) => *p,
                None => {
                    let f = f.clone();
                    let o = *o;
                    let f = Self::resolve(f, map);
                    let p = (f.0 + o.0, f.1 + o.1);
                    match map.get_mut(&this).unwrap() {
                        Position::From(_, _, _, po) => po.replace(p),
                        _ => unreachable!(),
                    };
                    p
                }
            },
        }
    }
}

pub fn star1(input: &str) -> anyhow::Result<()> {
    let mut positions = input
        .trim()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .flat_map(Position::from_str)
        .map(|p| (p.clone_name(), p))
        .collect::<HashMap<String, Position>>();

    let shovel = Position::resolve("SHOVEL".to_string(), &mut positions);

    println!("{},{}", shovel.0, shovel.1);

    Ok(())
}

// #[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
// enum Edge {
//     Between(usize, usize),
//     TwiceFrom(usize, usize),
//     OffsetFrom(usize, (isize, isize)),
// }

// pub fn star2(input: &str) -> anyhow::Result<()> {
//     let mut name_map = HashMap::new();
//     let mut known_points = HashMap::<_, (isize, isize)>::new();
//     let mut edges = Vec::new();
//     let mut unknown_queue = VecDeque::new();

//     input
//         .trim()
//         .lines()
//         .map(str::trim)
//         .filter(|l| !l.is_empty())
//         .try_for_each(|l| {
//             let (name, rest) = l.split_once(" is ").context("Malformed Position line!")?;

//             match rest.as_bytes()[0] {
//                 b'a' => {
//                     let pos = rest.split_once("at ").context("Malformed Position line!")?.1;
//                     let (x, y) = pos.split_once(",").context("Malformed Position line!")?;

//                     let nidx = name_map.len();
//                     let p = *name_map.entry(name).or_insert_with(|| (edges.push(HashSet::new()), nidx).1);

//                     known_points.insert(p, (x.parse()?, y.parse()?));
//                 },
//                 b'b' => {
//                     let both = rest.split_once("between ").context("Malformed Position line!")?.1;
//                     let (a, b) = both.split_once(" and ").context("Malformed Position line!")?;

//                     let nidx = name_map.len();
//                     let p = *name_map.entry(name).or_insert_with(|| (edges.push(HashSet::new()), nidx).1);
//                     let nidx = name_map.len();
//                     let a = *name_map.entry(a).or_insert_with(|| (edges.push(HashSet::new()), nidx).1);
//                     let nidx = name_map.len();
//                     let b = *name_map.entry(b).or_insert_with(|| (edges.push(HashSet::new()), nidx).1);

//                     edges[p].insert(Edge::Between(a, b));
//                     edges[a].insert(Edge::TwiceFrom(b, p));
//                     edges[b].insert(Edge::TwiceFrom(a, p));
//                 },
//                 _ => {
//                     let (pos, o) = rest.split_once(" from ").context("Malformed Position line!")?;
//                     let (xo, yo) = pos.split_once(",").context("Malformed Position line!")?;
//                     let (xo, yo) = (xo.parse()?, yo.parse()?);

//                     let nidx = name_map.len();
//                     let p = *name_map.entry(name).or_insert_with(|| (edges.push(HashSet::new()), nidx).1);
//                     let nidx = name_map.len();
//                     let o = *name_map.entry(o).or_insert_with(|| (edges.push(HashSet::new()), nidx).1);

//                     edges[p].insert(Edge::OffsetFrom(o, (xo, yo)));
//                     edges[o].insert(Edge::OffsetFrom(p, (-xo, -yo)));
//                 },
//             }

//             Ok::<_, anyhow::Error>(())
//         })?;

//     let mut changed = true;

//     while changed {
//         changed = false;
//         dbg!("ITER");

//         (0..edges.len()).for_each(|p| {
//             for (a, b) in edges[p].iter().flat_map(|e| match e {
//                 Edge::Between(a, b) => edges[p].iter().filter_map(move |e| Some(match e {
//                     Edge::Between(na, c) if a == na => (*b, *c),
//                     Edge::Between(c, na) if a == na => (*b, *c),
//                     Edge::Between(nb, c) if b == nb => (*a, *c),
//                     Edge::Between(c, nb) if b == nb => (*a, *c),
//                     _ => None?,
//                 })).collect_vec(),
//                 Edge::TwiceFrom(f, o) => edges[p].iter().filter_map(move |e| Some(match e {
//                     Edge::TwiceFrom(nf, c) if f == nf => (*o, *c),
//                     Edge::TwiceFrom(c, no) if o == no => (*f, *c),
//                     _ => None?
//                 })).collect_vec(),
//                 Edge::OffsetFrom(o, off) => edges[p].iter().filter_map(move |e| Some(match e {
//                     Edge::OffsetFrom(c, noff) if noff == off => (*o, *c),
//                     _ => None?
//                 })).collect_vec(),
//             }).collect_vec() {
//                 if edges[a].symmetric_difference(&edges[b]).count() == 0 { continue; }

//                 changed = true;

//                 edges[a].insert(Edge::OffsetFrom(b, (0, 0)));
//                 edges[b].insert(Edge::OffsetFrom(a, (0, 0)));
//                 let edgesb = edges[b].iter().copied().collect_vec();
//                 edges[a].extend(edgesb);
//                 let edgesa = edges[a].iter().copied().collect_vec();
//                 edges[b].extend(edgesa);

//                 for e in edges[a].iter().copied().collect_vec() {
//                     match e {
//                         Edge::Between(na, nb) => {
//                             edges[na].insert(Edge::TwiceFrom(nb, a));
//                             edges[nb].insert(Edge::TwiceFrom(na, a));
//                         },
//                         Edge::TwiceFrom(nf, no) => {
//                             edges[nf].insert(Edge::TwiceFrom(a, no));
//                             edges[no].insert(Edge::Between(nf, a));
//                         },
//                         Edge::OffsetFrom(no, off) => {
//                             edges[no].insert(Edge::OffsetFrom(a, (-off.0, -off.1)));
//                         },
//                     }
//                 }

//                 for e in edges[b].iter().copied().collect_vec() {
//                     match e {
//                         Edge::Between(na, nb) => {
//                             edges[na].insert(Edge::TwiceFrom(nb, b));
//                             edges[nb].insert(Edge::TwiceFrom(na, b));
//                         },
//                         Edge::TwiceFrom(nf, no) => {
//                             edges[nf].insert(Edge::TwiceFrom(b, no));
//                             edges[no].insert(Edge::Between(nf, b));
//                         },
//                         Edge::OffsetFrom(no, off) => {
//                             edges[no].insert(Edge::OffsetFrom(b, (-off.0, -off.1)));
//                         },
//                     }
//                 }
//             };
//         });
//     }

//     let mut counter = 1;

//     unknown_queue.extend((0..name_map.len()).filter(|p| !known_points.contains_key(p)).zip(repeat(0)));

//     let target_pos = *name_map.get("X").unwrap();

//     'outer: while let Some((p, c)) = unknown_queue.pop_front() {
//         if c == counter { break; }

//         for e in &edges[p] {
//             let np = match e {
//                 Edge::Between(a, b) => {
//                     let Some(a) = known_points.get(a) else { continue; };
//                     let Some(b) = known_points.get(b) else { continue; };

//                     ((a.0 + b.0) / 2, (a.1 + b.1) / 2)
//                 },
//                 Edge::TwiceFrom(f, o) => {
//                     let Some(f) = known_points.get(f) else { continue; };
//                     let Some(o) = known_points.get(o) else { continue; };

//                     ((o.0 - f.0) * 2 + f.0, (o.1 - f.1) * 2 + f.1)
//                 },
//                 Edge::OffsetFrom(o, off) => {
//                     let Some(o) = known_points.get(o) else { continue; };

//                     (o.0 + off.0, o.1 + off.1)
//                 },
//             };

//             if p == target_pos {
//                 println!("{},{}", np.0, np.1);
//                 break 'outer;
//             }

//             known_points.insert(p, np);
//             counter += 1;
//             continue 'outer;
//         }

//         unknown_queue.push_back((p, counter));
//     }

//     dbg!((known_points.len(), name_map.len()));

//     // name_map.iter().filter(|(_, v)| !known_points.contains_key(*v)).for_each(|(s, p)| {
//     //     println!("{}:", s);
//     //     for e in &edges[*p] {
//     //         match e {
//     //             Edge::Between(a, b) => println!("- Between {} and {}", name_map.iter().find_map(|(k, v)| (v == a).then_some(k)).unwrap(), name_map.iter().find_map(|(k, v)| (v == b).then_some(k)).unwrap()),
//     //             Edge::TwiceFrom(f, o) => println!("- Twice to {} from {}", name_map.iter().find_map(|(k, v)| (v == o).then_some(k)).unwrap(), name_map.iter().find_map(|(k, v)| (v == f).then_some(k)).unwrap()),
//     //             Edge::OffsetFrom(o, (xo, yo)) => println!("- At {} + ({},{})", name_map.iter().find_map(|(k, v)| (v == o).then_some(k)).unwrap(), xo, yo),
//     //         }
//     //     }
//     // });

//     Ok(())
// }

pub fn star2(input: &str) -> anyhow::Result<()> {
    let mut name_map = HashMap::new();

    let solver = Solver::new();

    input
        .trim()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .try_for_each(|l| {
            let (name, rest) = l.split_once(" is ").context("Malformed Position line!")?;

            match rest.as_bytes()[0] {
                b'a' => {
                    let pos = rest
                        .split_once("at ")
                        .context("Malformed Position line!")?
                        .1;
                    let (x, y) = pos.split_once(",").context("Malformed Position line!")?;

                    let p = name_map.entry(name).or_insert_with(|| {
                        (
                            Real::fresh_const(&format!("{}-X", name)),
                            Real::fresh_const(&format!("{}-Y", name)),
                        )
                    });

                    solver.push();
                    solver.assert(p.0.eq(Real::from_rational(x.parse::<i64>()?, 1)));
                    solver.assert(p.1.eq(Real::from_rational(y.parse::<i64>()?, 1)));
                    if solver.check() == z3::SatResult::Unsat {
                        dbg!(l);
                        let _ = solver.pop(1);
                    }
                }
                b'b' => {
                    let both = rest
                        .split_once("between ")
                        .context("Malformed Position line!")?
                        .1;
                    let (a, b) = both
                        .split_once(" and ")
                        .context("Malformed Position line!")?;

                    let p = name_map
                        .entry(name)
                        .or_insert_with(|| {
                            (
                                Real::fresh_const(&format!("{}-X", name)),
                                Real::fresh_const(&format!("{}-Y", name)),
                            )
                        })
                        .clone();
                    let a = name_map
                        .entry(a)
                        .or_insert_with(|| {
                            (
                                Real::fresh_const(&format!("{}-X", a)),
                                Real::fresh_const(&format!("{}-Y", a)),
                            )
                        })
                        .clone();
                    let b = name_map
                        .entry(b)
                        .or_insert_with(|| {
                            (
                                Real::fresh_const(&format!("{}-X", b)),
                                Real::fresh_const(&format!("{}-Y", b)),
                            )
                        })
                        .clone();

                    solver.push();
                    solver.assert((p.0 * Real::from_rational(2, 1)).eq(b.0 + a.0));
                    solver.assert((p.1 * Real::from_rational(2, 1)).eq(b.1 + a.1));
                    if solver.check() == z3::SatResult::Unsat {
                        dbg!(l);
                        let _ = solver.pop(1);
                    }
                }
                _ => {
                    let (pos, o) = rest
                        .split_once(" from ")
                        .context("Malformed Position line!")?;
                    let (xo, yo) = pos.split_once(",").context("Malformed Position line!")?;
                    let (xo, yo) = (xo.parse::<i64>()?, yo.parse::<i64>()?);

                    let p = name_map
                        .entry(name)
                        .or_insert_with(|| {
                            (
                                Real::fresh_const(&format!("{}-X", name)),
                                Real::fresh_const(&format!("{}-Y", name)),
                            )
                        })
                        .clone();
                    let o = name_map
                        .entry(o)
                        .or_insert_with(|| {
                            (
                                Real::fresh_const(&format!("{}-X", o)),
                                Real::fresh_const(&format!("{}-Y", o)),
                            )
                        })
                        .clone();

                    solver.push();
                    solver.assert(p.0.eq(o.0 + Real::from_rational(xo, 1)));
                    solver.assert(p.1.eq(o.1 + Real::from_rational(yo, 1)));
                    if solver.check() == z3::SatResult::Unsat {
                        dbg!(l);
                        let _ = solver.pop(1);
                    }
                }
            }

            Ok::<_, anyhow::Error>(())
        })?;

    let target = name_map.get("X").unwrap().clone();

    println!(
        "{:?},{:?}",
        solver
            .get_model()
            .map(|m| m.eval(&target.0, false))
            .unwrap()
            .unwrap(),
        solver
            .get_model()
            .map(|m| m.eval(&target.1, false))
            .unwrap()
            .unwrap()
    );

    Ok(())
}
