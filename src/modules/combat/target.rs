//! Shared target sorting for combat modules.

#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub id: u32,
    pub pos: [f64; 3],
    pub health: f32,
    pub distance: f64,
}

/// How a module ranks candidate targets. Indexes match the `priority` choice lists.
pub fn pick(targets: &[Target], priority: usize) -> Option<Target> {
    let mut best: Option<&Target> = None;
    for target in targets {
        let better = match best {
            None => true,
            Some(current) => match priority {
                0 => target.distance < current.distance,
                1 => target.health < current.health,
                _ => target.distance < current.distance,
            },
        };
        if better {
            best = Some(target);
        }
    }
    best.cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Target> {
        vec![
            Target {
                id: 1,
                pos: [0.0, 64.0, 5.0],
                health: 20.0,
                distance: 5.0,
            },
            Target {
                id: 2,
                pos: [0.0, 64.0, 2.0],
                health: 8.0,
                distance: 2.0,
            },
        ]
    }

    #[test]
    fn picks_by_the_requested_priority() {
        assert_eq!(pick(&sample(), 0).unwrap().id, 2);
        assert_eq!(pick(&sample(), 1).unwrap().id, 2);
        let hurt = [
            Target {
                id: 3,
                pos: [0.0; 3],
                health: 4.0,
                distance: 9.0,
            },
            Target {
                id: 4,
                pos: [0.0; 3],
                health: 12.0,
                distance: 1.0,
            },
        ];
        assert_eq!(pick(&hurt, 0).unwrap().id, 4);
        assert_eq!(pick(&hurt, 1).unwrap().id, 3);
        assert!(pick(&[], 0).is_none());
    }
}
