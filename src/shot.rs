//! The `--shot <what> <file.png>` request: what to picture, where to write it, and where to put
//! the player. Pure parsing; `game/shot_link` stages the game and `shot_run` draws and saves it.

use std::path::PathBuf;

use macroquad::math::Vec2;

/// Every shot's run seed, so the same request draws the same picture.
pub const SEED: u64 = 1;
/// Ticks of the fixed step the world runs before the picture is taken (one second).
pub const SETTLE_TICKS: u32 = 120;
/// Ticks between pressing attack and the picture: the swing is part way through.
pub const SWING_TICKS: u32 = 5;

pub const USAGE: &str = "usage: hollow-steps --shot <what> <file.png> [--at X,Y] \
[--attack side|up|down] [--tier N]\n\
  <what>    title, pause, settings, confirm, shop, inventory, map, charms, result, or a room: first, second, boss,\n\
            hub, a number or room_<number>\n\
  --at      put the player's centre at X,Y (world pixels) before the world runs\n\
  --attack  take the picture during a swing (with --at, placed again for the swing, so a down\n\
            strike can be pictured in the air)\n\
  --tier    build the rooms at difficulty tier N (some enemies only appear above tier 0)";

/// What the picture is of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Subject {
    Title,
    Pause,
    Settings,
    Confirm,
    Shop,
    Inventory,
    Map,
    Charms,
    Result,
    /// A room by the name `room_preview` takes.
    Room(String),
}

impl Subject {
    fn from_name(name: &str) -> Self {
        match name {
            "title" => Self::Title,
            "pause" => Self::Pause,
            "settings" => Self::Settings,
            "confirm" => Self::Confirm,
            "shop" => Self::Shop,
            "inventory" => Self::Inventory,
            "map" => Self::Map,
            "charms" => Self::Charms,
            "result" => Self::Result,
            room => Self::Room(room.to_owned()),
        }
    }
}

/// Which way the pictured swing points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Swing {
    Side,
    Up,
    Down,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shot {
    pub subject: Subject,
    pub file: PathBuf,
    pub at: Option<Vec2>,
    pub attack: Option<Swing>,
    pub tier: u32,
}

/// The shot the program's arguments (without the program name) ask for, or `None` when `--shot`
/// is not among them, so the game starts as usual.
pub fn parse(args: &[String]) -> Result<Option<Shot>, String> {
    if !args.iter().any(|arg| arg == "--shot") {
        return Ok(None);
    }
    let fail = |message: String| format!("{message}\n{USAGE}");
    let (mut wanted, mut at, mut attack, mut tier) = (None, None, None, 0);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .filter(|value| !value.starts_with("--"))
                .ok_or_else(|| fail(format!("{arg} needs a value")))
        };
        match arg.as_str() {
            "--shot" => {
                if wanted.is_some() {
                    return Err(fail("one --shot at a time".to_owned()));
                }
                wanted = Some((value()?, value()?));
            }
            "--at" => at = Some(point(value()?).map_err(fail)?),
            "--attack" => {
                attack = Some(match value()?.as_str() {
                    "side" => Swing::Side,
                    "up" => Swing::Up,
                    "down" => Swing::Down,
                    other => return Err(fail(format!("--attack {other}: use side, up or down"))),
                });
            }
            "--tier" => {
                let text = value()?;
                tier = text
                    .parse()
                    .map_err(|_| fail(format!("--tier {text}: not a whole number")))?;
            }
            other => return Err(fail(format!("unknown argument {other}"))),
        }
    }
    let Some((subject, file)) = wanted else {
        return Err(fail("--shot needs a subject and a file".to_owned()));
    };
    let file = PathBuf::from(file);
    if file.extension().is_none_or(|extension| extension != "png") {
        return Err(fail(format!(
            "{}: the file must end in .png",
            file.display()
        )));
    }
    Ok(Some(Shot {
        subject: Subject::from_name(subject),
        file,
        at,
        attack,
        tier,
    }))
}

fn point(text: &str) -> Result<Vec2, String> {
    let number = |part: &str| part.trim().parse::<f32>().ok().filter(|n| n.is_finite());
    text.split_once(',')
        .and_then(|(x, y)| Some(Vec2::new(number(x)?, number(y)?)))
        .ok_or_else(|| format!("--at {text}: expected X,Y"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn a_launch_without_shot_is_a_normal_game() {
        assert_eq!(parse(&[]), Ok(None));
        assert_eq!(parse(&args("--something else")), Ok(None));
    }

    #[test]
    fn screens_and_rooms_are_told_apart() {
        let shot = parse(&args("--shot title a.png")).unwrap().unwrap();
        assert_eq!(shot.subject, Subject::Title);
        assert_eq!((shot.at, shot.attack, shot.tier), (None, None, 0));
        let shot = parse(&args("--shot room_101 a.png")).unwrap().unwrap();
        assert_eq!(shot.subject, Subject::Room("room_101".to_owned()));
    }

    #[test]
    fn the_player_can_be_placed_and_made_to_swing() {
        let shot = parse(&args(
            "--at 300,200.5 --attack down --shot first a.png --tier 2",
        ))
        .unwrap()
        .unwrap();
        assert_eq!(shot.at, Some(Vec2::new(300.0, 200.5)));
        assert_eq!(shot.attack, Some(Swing::Down));
        assert_eq!(shot.tier, 2);
    }

    #[test]
    fn a_bad_request_is_refused_and_does_not_start_the_game() {
        for bad in [
            "--shot",
            "--shot first",
            "--shot first a.jpg",
            "--shot first --at",
            "--shot first a.png --at 3",
            "--shot first a.png --at nan,2",
            "--shot first a.png --attack left",
            "--shot first a.png --tier -1",
            "--shot first a.png --shot hub b.png",
            "--shot first a.png extra",
        ] {
            assert!(parse(&args(bad)).is_err(), "{bad}");
        }
    }
}
