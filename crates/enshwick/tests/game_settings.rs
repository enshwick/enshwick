//! Game settings: typed reads and a change, as the loader receives them.

#[cfg(test)]
mod tests {
    use std::sync::OnceLock;
    use std::time::Duration;

    use enshwick::WorldError;
    use enshwick::abi::Status;
    use enshwick::game_settings::{
        GameSettings, GameSettingsPreset, RandomSpawnerAmount, SettingsRead,
        TamingStartleRepercussion, WeatherFrequency,
    };
    use enshwick::{Load, Mod, Off};

    static SETTINGS: OnceLock<GameSettings> = OnceLock::new();

    struct Tuning;

    impl Mod for Tuning {
        fn init(load: &mut Load<'_>) -> Result<Self, Off> {
            let _first = SETTINGS.set(load.game_settings()?);
            Ok(Self)
        }
    }

    enshwick::test::declare_mod!(
        Tuning,
        r#"
        id = "you.tuning"
        side = "server"
        "#
    );

    fn check_legacy_fishing(
        settings: &GameSettings,
        difficulty: enshwick::game_settings::GenericDifficulty,
    ) {
        assert_eq!(
            difficulty,
            enshwick::game_settings::GenericDifficulty::Normal
        );
        settings
            .change(|s| s.fishing_difficulty = enshwick::game_settings::GenericDifficulty::Hard)
            .unwrap();
        assert_eq!(
            settings.read().unwrap().settings.fishing_difficulty,
            enshwick::game_settings::GenericDifficulty::Hard
        );
        assert_eq!(
            settings
                .change(|s| s.fishing_difficulty =
                    enshwick::game_settings::GenericDifficulty::Unavailable),
            Err(WorldError::BadArgs)
        );
    }

    #[test]
    fn settings_read_typed_and_change_in_place() {
        let loader = enshwick::test::FakeHost::new().game_settings().install();
        // SAFETY: both functions are the exports of this file's `declare_mod!(Tuning)`.
        let status =
            unsafe { loader.start(enshwick_mod_query, enshwick_mod_init, enshwick_mod_ready) };
        assert_eq!(status, Status::OK);
        let settings = SETTINGS.get().unwrap();

        assert_eq!(
            settings.read().err(),
            Some(WorldError::Unavailable),
            "no world runs yet"
        );
        loader.set_default_game_settings();
        let elsewhere = std::thread::spawn(|| SETTINGS.get().unwrap().read().err())
            .join()
            .unwrap();
        assert_eq!(
            elsewhere,
            Some(WorldError::WrongThread),
            "read on the game thread only"
        );
        let SettingsRead {
            settings: now,
            preset,
            ..
        } = settings.read().unwrap();
        assert_eq!(preset, GameSettingsPreset::Default);
        assert!(now.enable_durability);
        assert_eq!(now.weather_frequency, WeatherFrequency::Normal);
        check_legacy_fishing(settings, now.fishing_difficulty);
        assert_eq!(now.day_time_duration, Duration::from_mins(30));
        assert_eq!(now.flame_level_fog_removal, 11);
        assert!((now.perk_upgrade_recycling_factor - 0.5).abs() < f32::EPSILON);
        assert_eq!(now.random_spawner_amount, RandomSpawnerAmount::Automatic);
        assert_eq!(
            now.taming_startle_repercussion,
            TamingStartleRepercussion::LoseSomeProgress
        );
        assert_eq!(now.from_hunger_to_starving, Duration::from_mins(10));

        let changed = settings
            .change(|s| {
                s.enemy_damage_factor = 2.5;
                s.weather_frequency = WeatherFrequency::Disabled;
            })
            .unwrap();
        assert!((changed.enemy_damage_factor - 2.5).abs() < f32::EPSILON);
        let SettingsRead {
            settings: after,
            preset,
            ..
        } = settings.read().unwrap();
        assert_eq!(
            preset,
            GameSettingsPreset::Custom,
            "a change makes the preset custom"
        );
        assert!((after.enemy_damage_factor - 2.5).abs() < f32::EPSILON);
        assert_eq!(after.weather_frequency, WeatherFrequency::Disabled);
        assert_eq!(after.day_time_duration, now.day_time_duration, "untouched");

        assert_eq!(
            settings.change(|s| s.night_time_duration = Duration::ZERO),
            Err(WorldError::BadArgs)
        );
        assert_eq!(
            settings.change(|s| s.player_health_factor = f32::NAN),
            Err(WorldError::BadArgs)
        );

        assert!(
            loader.kept_game_settings().is_empty(),
            "a change keeps nothing"
        );
        settings.keep(|s| s.boss_health_factor = 3.0).unwrap();
        let kept = loader.kept_game_settings();
        let held: Vec<usize> = (0..kept.len()).filter(|&i| kept[i].is_some()).collect();
        assert_eq!(held, vec![0x6e, 0x6f], "only the bytes the change moved");
        assert_eq!(
            &loader.game_settings().unwrap().0[0x6c..0x70],
            &3.0f32.to_le_bytes()
        );
        settings.forget_kept().unwrap();
        assert!(loader.kept_game_settings().is_empty());

        // SAFETY: the fake's table is a static, aligned and never written.
        let api = unsafe { &*loader.api() };
        let mask = [1u8; 4];
        let forget = |mask: *const u8, size| {
            (api.set_game_settings)(loader.handle(), core::ptr::null(), mask, size)
        };
        assert_eq!(
            forget(mask.as_ptr(), 4),
            Status::BAD_ARGS,
            "a mask with no data"
        );
        assert_eq!(
            forget(core::ptr::null(), 4),
            Status::BAD_ARGS,
            "a size with no data"
        );
        assert_eq!(forget(core::ptr::null(), 0), Status::OK);
    }
}

#[cfg(test)]
mod without_fishing {
    use enshwick::abi::Status;
    use enshwick::game_settings::{GameSettings, GenericDifficulty};
    use enshwick::{Load, Mod, Off, WorldError};
    use std::sync::OnceLock;

    static SETTINGS: OnceLock<GameSettings> = OnceLock::new();
    struct Tuning;
    impl Mod for Tuning {
        fn init(load: &mut Load<'_>) -> Result<Self, Off> {
            let _first = SETTINGS.set(load.game_settings()?);
            Ok(Self)
        }
    }

    enshwick::test::declare_mod!(
        Tuning,
        r#"
        id = "you.tuning-no-fishing"
        side = "server"
    "#
    );

    #[test]
    fn removed_fishing_does_not_disable_settings_or_write_padding() {
        let loader = enshwick::test::FakeHost::new()
            .game_settings_without_fishing()
            .install();
        // SAFETY: the functions are the exports of this module's test mod.
        let status =
            unsafe { loader.start(enshwick_mod_query, enshwick_mod_init, enshwick_mod_ready) };
        assert_eq!(status, Status::OK);
        let settings = SETTINGS.get().unwrap();
        loader.set_default_game_settings();
        let (mut bytes, preset) = loader.game_settings().unwrap();
        bytes[0x2f] = 0xa7; // unused byte on the current server, not a setting
        loader.set_game_settings(bytes, preset);
        assert_eq!(
            settings.read().unwrap().settings.fishing_difficulty,
            GenericDifficulty::Unavailable
        );
        settings.change(|s| s.enemy_damage_factor = 2.5).unwrap();
        settings.keep(|s| s.boss_health_factor = 3.0).unwrap();
        assert_eq!(loader.game_settings().unwrap().0[0x2f], 0xa7);
        assert!(
            loader
                .kept_game_settings()
                .get(0x2f)
                .is_none_or(Option::is_none)
        );
        let before = loader.game_settings().unwrap();
        assert_eq!(
            settings.change(|s| s.fishing_difficulty = GenericDifficulty::Normal),
            Err(WorldError::BadArgs)
        );
        assert_eq!(
            settings.keep(|s| s.fishing_difficulty = GenericDifficulty::Other(0)),
            Err(WorldError::BadArgs)
        );
        assert_eq!(loader.game_settings().unwrap(), before);
        settings.forget_kept().unwrap();
    }
}
