use super::*;

unsafe extern "C" fn zelda_dein_move_exec(weapon: &mut L2CWeaponCommon) -> L2CValue {
    // Decs
    let w_boma = weapon.module_accessor;

    // If reflected, ret
    if WorkModule::is_flag(w_boma, *WEAPON_ZELDA_DEIN_STATUS_WORK_FLAG_REFLECT) { return 0.into(); }

    // Get projectile info
    let homing_frame = WorkModule::get_float(w_boma, WEAPON_ZELDA_DEIN_INSTANCE_WORK_ID_FLOAT_HOMING_FRAME);
    let speed_limit = WorkModule::get_float(w_boma, WEAPON_ZELDA_DEIN_INSTANCE_WORK_ID_FLOAT_SPEED_LIMIT);
    let accel = WorkModule::get_float(w_boma, WEAPON_ZELDA_DEIN_INSTANCE_WORK_ID_FLOAT_ACCEL);
    let status_frame = weapon.global_table[STATUS_FRAME].get_f32();

    // Declare x and y speeds
    let init_speed_x = WorkModule::get_float(w_boma, WEAPON_ZELDA_DEIN_STATUS_WORK_ID_INIT_SPEED_X);
    let init_speed_y = WorkModule::get_float(w_boma, WEAPON_ZELDA_DEIN_STATUS_WORK_ID_INIT_SPEED_Y);
    let energy_type = KineticModule::get_energy(w_boma, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL) as *mut smash::app::KineticEnergy;
    let speed_start_x: f32 = if status_frame != 1.0 { lua_bind::KineticEnergy::get_speed_x(energy_type) } else { init_speed_x };
    let speed_start_y: f32 = if status_frame != 1.0 { lua_bind::KineticEnergy::get_speed_y(energy_type) } else { init_speed_y };
    let speed_start = (speed_start_x.powf(2.0) + speed_start_y.powf(2.0)).powf(0.5);
    let mut speed_x = speed_start_x;
    let mut speed_y = speed_start_y;

    // Move straight or home
    let target = if status_frame < homing_frame { find_dein_target(w_boma) } else { None };
    if let Some((dx, dy)) = target {
        // Homing movement

        // Compute x and y components to be added to new speed
        let c = (dx * dx + dy * dy).sqrt().max(0.001);
        let accel_x = if accel != 0.0 { dx / c * accel } else { dx / c };
        let accel_y = if accel != 0.0 { dy / c * accel } else { dy / c };

        // Add acceleration to current speeds
        speed_x = if accel != 0.0 { speed_x + accel_x } else { speed_start * accel_x };
        speed_y = if accel != 0.0 { speed_y + accel_y } else { speed_start * accel_y };
    } else {
        // Straight movement

        // Calculate direction
        let dir_x = if speed_start != 0.0 { speed_x / speed_start } else { PostureModule::lr(w_boma) };
        let dir_y = if speed_start != 0.0 { speed_y / speed_start } else { 0.0 };

        // Calculate componential acceleration
        let accel_x = accel * dir_x;
        let accel_y = accel * dir_y;

        // Add acceleration to current speeds
        speed_x = speed_x + accel_x;
        speed_y = speed_y + accel_y;
    }

    // Bounce off stage
    if WorkModule::get_int(w_boma, WEAPON_ZELDA_DEIN_INSTANCE_WORK_ID_INT_TYPE) == DEIN_TYPE_DIFFUSION {
        if let Some((bounce_x, bounce_y)) = dein_bounce(w_boma, speed_x, speed_y) {
            speed_x = bounce_x;
            speed_y = bounce_y;
        }
    }

    // Limit speed
    let final_total_speed = (speed_x.powf(2.0) + speed_y.powf(2.0)).powf(0.5);
    if final_total_speed > speed_limit {
        let scale = speed_limit / final_total_speed;
        speed_x = speed_x * scale;
        speed_y = speed_y * scale;
    }
    // Set speed
    sv_kinetic_energy!(set_speed, weapon, *WEAPON_KINETIC_ENERGY_RESERVE_ID_NORMAL, speed_x, speed_y);
    return 0.into();
}

// Rets speed after a bounce
unsafe fn dein_bounce(boma: *mut BattleObjectModuleAccessor, speed_x: f32, speed_y: f32) -> Option<(f32, f32)> {
    let speed = (speed_x * speed_x + speed_y * speed_y).sqrt();
    if speed == 0.0 {
        return None;
    }
    let (dir_x, dir_y) = (speed_x / speed, speed_y / speed);
    let (x, y) = (PostureModule::pos_x(boma), PostureModule::pos_y(boma));
    let reach = speed + DEIN_DIFFUSION_BOUNCE_RAY_MARGIN;
    ray_hit(boma, x, y, dir_x * reach, dir_y * reach)?;

    // Get slope
    let (side_x, side_y) = (-dir_y * DEIN_DIFFUSION_BOUNCE_PROBE_OFFSET, dir_x * DEIN_DIFFUSION_BOUNCE_PROBE_OFFSET);
    let left = ray_hit(boma, x + side_x, y + side_y, dir_x * reach * 2.0, dir_y * reach * 2.0);
    let right = ray_hit(boma, x - side_x, y - side_y, dir_x * reach * 2.0, dir_y * reach * 2.0);
    if let (Some((left_x, left_y)), Some((right_x, right_y))) = (left, right) {
        let (along_x, along_y) = (left_x - right_x, left_y - right_y);
        let length = (along_x * along_x + along_y * along_y).sqrt();
        if length > 0.001 {
            // Mirror speed
            let (along_x, along_y) = (along_x / length, along_y / length);
            let dot = speed_x * along_x + speed_y * along_y;
            return Some((2.0 * dot * along_x - speed_x, 2.0 * dot * along_y - speed_y));
        }
    }

    Some((-speed_x, -speed_y))
}

// Location of ray hit
unsafe fn ray_hit(boma: *mut BattleObjectModuleAccessor, x: f32, y: f32, ray_x: f32, ray_y: f32) -> Option<(f32, f32)> {
    let mut out = RayOut { v: Vector2f { x: 0.0, y: 0.0 }, _pad: [0.0; 2] };
    if GroundModule::ray_check_hit_pos(boma, &Vector2f { x, y }, &Vector2f { x: ray_x, y: ray_y }, &mut out.v, true) {
        Some((out.v.x, out.v.y))
    } else {
        None
    }
}

// fixes an annoying crash
#[repr(C, align(16))]
struct RayOut {
    v: Vector2f,
    _pad: [f32; 2],
}

// Find target
unsafe fn find_dein_target(boma: *mut BattleObjectModuleAccessor) -> Option<(f32, f32)> {
    let owner_id = WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32;
    let (x, y) = (PostureModule::pos_x(boma), PostureModule::pos_y(boma));
    let mut best: Option<((f32, f32), f32)> = None;
    for (t_boma, aim_y) in dein_candidates(owner_id) {
        // Get distance
        let dx = PostureModule::pos_x(t_boma) - x;
        let dy = PostureModule::pos_y(t_boma) + aim_y - y;
        let distance = (dx * dx + dy * dy).sqrt();

        // ret closest
        if best.map_or(true, |(_, best_distance)| distance < best_distance) {
            best = Some(((dx, dy), distance));
        }
    }
    best.map(|(offset, _)| offset)
}

// Rets everything dein can target & their aim_ys
unsafe fn dein_candidates(owner_id: u32) -> Vec<(*mut BattleObjectModuleAccessor, f32)> {
    let mut out = Vec::new();
    for i in 0..lua_bind::FighterManager::entry_count(singletons::FighterManager()) {
        // Ignore owner and inactive
        let id = Fighter::get_id_from_entry_id(i);
        if id == owner_id || !sv_battle_object::is_active(id) {
            continue;
        }

        // Ignore KO'd fighters
        let f_boma = sv_battle_object::module_accessor(id);
        if StatusModule::status_kind(f_boma) != *FIGHTER_STATUS_KIND_DEAD {
            out.push((f_boma, WorkModule::get_param_float(f_boma, hash40("height"), 0) / 2.0));
        }

        // Handle popo/nana
        if smash::app::utility::get_kind(&mut *f_boma) == *FIGHTER_KIND_POPO {
            let partner = WorkModule::get_int(f_boma, *FIGHTER_POPO_INSTANCE_WORK_ID_INT_PARTNER_OBJECT_ID) as u32;
            if partner != 0 && sv_battle_object::is_active(partner) {
                let p_boma = sv_battle_object::module_accessor(partner);
                if StatusModule::status_kind(p_boma) != *FIGHTER_STATUS_KIND_DEAD {
                    out.push((p_boma, WorkModule::get_param_float(p_boma, hash40("height"), 0) / 2.0));
                }
            }
        }
    }

    // Get all items
    let items = singletons::ItemManager();
    for i in 0..lua_bind::ItemManager::get_num_of_active_item_all(items) {
        let item = lua_bind::ItemManager::get_active_item(items, i) as *mut smash::app::Item;
        if item.is_null() {
            continue;
        }
        let i_boma = lua_bind::Item::item_module_accessor(item) as *mut BattleObjectModuleAccessor;

        // Only if item has hurtboxes & not invincible
        let damageable = HitModule::get_part_size(i_boma, 0) > 0 && HitModule::get_total_status(i_boma, 0) as i32 == *HIT_STATUS_NORMAL;
        if !damageable {
            continue;
        }

        // Add aim_y, only ret if exists
        // Also works as a filter
        if let Some(aim_y) = item_aim_y(smash::app::utility::get_kind(&mut *i_boma)) {
            out.push((i_boma, aim_y));
        }
    }
    out
}

// Rets aim_y for agent if exists
fn item_aim_y(kind: i32) -> Option<f32> {
    let assists_pokemon: [i32; 114] = [
        *ITEM_KIND_ANDROSS,
        *ITEM_KIND_GOROH,
        *ITEM_KIND_WALUIGI,
        *ITEM_KIND_STAFY,
        *ITEM_KIND_DEVIL,
        *ITEM_KIND_METROID,
        *ITEM_KIND_HAMMERBROS,
        *ITEM_KIND_JOE,
        *ITEM_KIND_JEFF,
        *ITEM_KIND_SHADOW,
        *ITEM_KIND_WRIGHT,
        *ITEM_KIND_LIN,
        *ITEM_KIND_NINTENDOGS,
        *ITEM_KIND_MIDNA,
        *ITEM_KIND_MOTHERBRAIN,
        *ITEM_KIND_ELEKA,
        *ITEM_KIND_GHIRAHIM,
        *ITEM_KIND_STARMAN,
        *ITEM_KIND_SHERIFF,
        *ITEM_KIND_SKULLKID,
        *ITEM_KIND_ASHLEY,
        *ITEM_KIND_WANWAN,
        *ITEM_KIND_MONSTERS,
        *ITEM_KIND_KAWASHIMA,
        *ITEM_KIND_RIKI,
        *ITEM_KIND_TVGAME,
        *ITEM_KIND_SABLE,
        *ITEM_KIND_TAKAMARU,
        *ITEM_KIND_NIGHTMARE,
        *ITEM_KIND_JIRO,
        *ITEM_KIND_ROBIN,
        *ITEM_KIND_CYBORG,
        *ITEM_KIND_GUILE,
        *ITEM_KIND_SHIOKARAZU,
        *ITEM_KIND_KRYSTAL,
        *ITEM_KIND_MOON,
        *ITEM_KIND_ZERO,
        *ITEM_KIND_ALUCARD,
        *ITEM_KIND_AKIRA,
        *ITEM_KIND_BOMBERMAN,
        *ITEM_KIND_DARKKNIGHT,
        *ITEM_KIND_HEBIGARASU,
        *ITEM_KIND_KAWASAKI,
        *ITEM_KIND_LIOLEUS,
        *ITEM_KIND_SHOVELKNIGHT,
        *ITEM_KIND_RODIN,
        *ITEM_KIND_KNUCKLES,
        *ITEM_KIND_KOZUKATA,
        *ITEM_KIND_SUKAPON,
        *ITEM_KIND_BAITO,
        *ITEM_KIND_CLAPTRAP,
        *ITEM_KIND_DRIVER,
        *ITEM_KIND_DOSSUN,
        *ITEM_KIND_SPRINGMAN,
        *ITEM_KIND_WILYCAPSULE,
        *ITEM_KIND_FLYANDHAND,
        *ITEM_KIND_VINCE,
        *ITEM_KIND_TIKI,
        *ITEM_KIND_NIKKI,

        *ITEM_KIND_NYARTH,
        *ITEM_KIND_MARUMINE,
        *ITEM_KIND_TOSAKINTO,
        *ITEM_KIND_HITODEMAN,
        *ITEM_KIND_KABIGON,
        *ITEM_KIND_TOGEPY,
        *ITEM_KIND_KIREIHANA,
        *ITEM_KIND_SIRNIGHT,
        *ITEM_KIND_METAGROSS,
        *ITEM_KIND_FIRE,
        *ITEM_KIND_MEW,
        *ITEM_KIND_ENTEI,
        *ITEM_KIND_SUICUNE,
        *ITEM_KIND_LUGIA,
        *ITEM_KIND_LATIASLATIOS,
        *ITEM_KIND_KYOGRE,
        *ITEM_KIND_DEOXYS,
        *ITEM_KIND_EIEVUI,
        *ITEM_KIND_YUKINOOH,
        *ITEM_KIND_YAYAKOMA,
        *ITEM_KIND_KOFUURAI,
        *ITEM_KIND_MAAIIKA,
        *ITEM_KIND_GIRATINA,
        *ITEM_KIND_DARKRAI,
        *ITEM_KIND_ZOROARK,
        *ITEM_KIND_MELOETTA,
        *ITEM_KIND_GENESECT,
        *ITEM_KIND_TSUTARJA,
        *ITEM_KIND_MIJUMARU,
        *ITEM_KIND_HARIMARON,
        *ITEM_KIND_FOKKO,
        *ITEM_KIND_GOGOAT,
        *ITEM_KIND_PEROPPAFU,
        *ITEM_KIND_DEDENNE,
        *ITEM_KIND_PALKIA,
        *ITEM_KIND_ARCEUS,
        *ITEM_KIND_VICTINI,
        *ITEM_KIND_KYUREM,
        *ITEM_KIND_KELDEO,
        *ITEM_KIND_XERNEAS,
        *ITEM_KIND_METAMON,
        *ITEM_KIND_ROKONA,
        *ITEM_KIND_NASSYA,
        *ITEM_KIND_KITERUGUMA,
        *ITEM_KIND_MIMIKKYU,
        *ITEM_KIND_SOLGALEO,
        *ITEM_KIND_LUNALA,
        *ITEM_KIND_ROKON,
        *ITEM_KIND_RAICHUA,
        *ITEM_KIND_NAMAKOBUSHI,
        *ITEM_KIND_TOGEDEMARU,
        *ITEM_KIND_KASEY,
        *ITEM_KIND_KAPUKOKEKO,
        *ITEM_KIND_MARSHADOW,
        *ITEM_KIND_HASSAM,
    ];
    let bosses: [i32; 12] = [
        *ITEM_KIND_MASTERHAND,
        *ITEM_KIND_CRAZYHAND,
        *ITEM_KIND_GALLEOM,
        *ITEM_KIND_GANONBOSS,
        *ITEM_KIND_DRACULA,
        *ITEM_KIND_DRACULA2,
        *ITEM_KIND_MARX,
        *ITEM_KIND_LIOLEUSBOSS,
        *ITEM_KIND_KOOPAG,
        *ITEM_KIND_KIILA,
        *ITEM_KIND_DARZ,
        *ITEM_KIND_PLAYABLE_MASTERHAND,
    ];

    if assists_pokemon.contains(&kind) {
        Some(DEIN_ASSIST_AIM_Y)
    } else if bosses.contains(&kind) {
        Some(DEIN_BOSS_AIM_Y)
    } else {
        None
    }
}

unsafe extern "C" fn zelda_dein_move_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let w_boma = weapon.module_accessor;
    let o_boma = &mut *sv_battle_object::module_accessor((WorkModule::get_int(w_boma, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER)) as u32);
    let dein_type = WorkModule::get_int(o_boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_INT_DEIN_TYPE); // This code takes the dein_type from phosphora and applies it to the projectile. Do not change
    let facing = PostureModule::lr(w_boma);
    if dein_type == DEIN_TYPE_DIFFUSION {
        // Calc speed from stick angle
        let mut speed_x = DEIN_DIFFUSION_INIT_SPEED_X;
        let mut speed_y = 0.0;
        let stick_y = ControlModule::get_stick_y(o_boma);
        if stick_y > DEIN_DIFFUSION_STICK_Y_THRESHOLD {
            speed_x = DEIN_DIFFUSION_INIT_SPEED_X_ANGLED;
            speed_y = DEIN_DIFFUSION_INIT_SPEED_Y_ANGLED;
        } else if stick_y < -DEIN_DIFFUSION_STICK_Y_THRESHOLD {
            speed_x = DEIN_DIFFUSION_INIT_SPEED_X_ANGLED;
            speed_y = -DEIN_DIFFUSION_INIT_SPEED_Y_ANGLED;
        }

        WorkModule::set_float(w_boma, DEIN_DIFFUSION_LIFE, *WEAPON_ZELDA_DEIN_STATUS_WORK_FLOAT_LIFE);
        WorkModule::set_float(w_boma, DEIN_DIFFUSION_HOMING_FRAME, WEAPON_ZELDA_DEIN_INSTANCE_WORK_ID_FLOAT_HOMING_FRAME);
        WorkModule::set_float(w_boma, DEIN_DIFFUSION_SPEED_LIMIT, WEAPON_ZELDA_DEIN_INSTANCE_WORK_ID_FLOAT_SPEED_LIMIT);
        WorkModule::set_float(w_boma, DEIN_DIFFUSION_ACCEL, WEAPON_ZELDA_DEIN_INSTANCE_WORK_ID_FLOAT_ACCEL);
        WorkModule::set_float(w_boma, speed_x * facing, WEAPON_ZELDA_DEIN_STATUS_WORK_ID_INIT_SPEED_X);
        WorkModule::set_float(w_boma, speed_y, WEAPON_ZELDA_DEIN_STATUS_WORK_ID_INIT_SPEED_Y);
    } else if dein_type == DEIN_TYPE_BIG {
        WorkModule::set_float(w_boma, DEIN_BIG_LIFE, *WEAPON_ZELDA_DEIN_STATUS_WORK_FLOAT_LIFE);
        WorkModule::set_float(w_boma, DEIN_BIG_HOMING_FRAME, WEAPON_ZELDA_DEIN_INSTANCE_WORK_ID_FLOAT_HOMING_FRAME);
        WorkModule::set_float(w_boma, DEIN_BIG_SPEED_LIMIT, WEAPON_ZELDA_DEIN_INSTANCE_WORK_ID_FLOAT_SPEED_LIMIT);
        WorkModule::set_float(w_boma, DEIN_BIG_ACCEL, WEAPON_ZELDA_DEIN_INSTANCE_WORK_ID_FLOAT_ACCEL);
        WorkModule::set_float(w_boma, 0.0, WEAPON_ZELDA_DEIN_STATUS_WORK_ID_INIT_SPEED_X);
        WorkModule::set_float(w_boma, 0.0, WEAPON_ZELDA_DEIN_STATUS_WORK_ID_INIT_SPEED_Y);
    }
    WorkModule::set_int(w_boma, dein_type, WEAPON_ZELDA_DEIN_INSTANCE_WORK_ID_INT_TYPE);
    MotionModule::change_motion(weapon.module_accessor, Hash40::new("move"), 0.0, 1.0, false, 0.0, false, false);
    weapon.fastshift(L2CValue::Ptr(zelda_dein_move_main_loop as *const () as _))
}

unsafe extern "C" fn zelda_dein_move_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let w_boma = weapon.module_accessor;
    if WorkModule::get_float(w_boma, *WEAPON_ZELDA_DEIN_STATUS_WORK_FLOAT_LIFE) > 0.0 {
        WorkModule::add_float(w_boma, -1.0, *WEAPON_ZELDA_DEIN_STATUS_WORK_FLOAT_LIFE);
        return 0.into();
    }
    weapon.change_status(WEAPON_ZELDA_DEIN_STATUS_KIND_TAME.into(), false.into());
    return 0.into();
}

unsafe extern "C" fn zelda_dein_move_end(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let w_boma = weapon.module_accessor;
    let is_big = WorkModule::get_int(w_boma, WEAPON_ZELDA_DEIN_INSTANCE_WORK_ID_INT_TYPE) == DEIN_TYPE_BIG;
    let shot = if is_big { Hash40::new("phosphora_big_shot") } else { Hash40::new("phosphora_diffusion_shot") };
    EffectModule::kill_kind(w_boma, shot, true, true);
    if is_big {
        macros::EFFECT(weapon, Hash40::new("phosphora_din_bullet_end"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 2.0, 0, 0, 0, 0, 0, 0, false);
    } else {
        macros::EFFECT(weapon, Hash40::new("phosphora_diffusion_shot_end"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.5, 0, 0, 0, 0, 0, 0, false);
    }
    return 0.into();
}

unsafe extern "C" fn zelda_dein_game_move(agent: &mut L2CAgentBase) {
    let dein_type = WorkModule::get_int(agent.module_accessor, WEAPON_ZELDA_DEIN_INSTANCE_WORK_ID_INT_TYPE);
    if dein_type == DEIN_TYPE_DIFFUSION {
        if macros::is_excute(agent) {
            macros::ATTACK_FP(agent, 0, 0, Hash40::new("top"), 8.0, 60, 80, 0, 40, 3.8, 0.0, 0.0, 0.0, Hash40::new("collision_attr_elec"), 0.0, 1.0, 1.0, false, false, 0, *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *COLLISION_SITUATION_MASK_GA, false, *ATTACK_REGION_NONE, *COLLISION_CATEGORY_MASK_ALL, false, *COLLISION_PART_MASK_ALL, false, true, true, true, 0, false, false, *ATTACK_LR_CHECK_SPEED, false, false, false, false, false, *COLLISION_SHAPE_TYPE_SPHERE);
        }
    } else if dein_type == DEIN_TYPE_BIG {
        if macros::is_excute(agent) {
            macros::ATTACK_FP(agent, 0, 0, Hash40::new("top"), 14.0, 45, 95, 0, 40, 7.8, 0.0, 0.0, 0.0, Hash40::new("collision_attr_elec"), 0.0, 1.8, 1.4, false, false, 10, *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *COLLISION_SITUATION_MASK_GA, false, *ATTACK_REGION_NONE, *COLLISION_CATEGORY_MASK_ALL, false, *COLLISION_PART_MASK_ALL, false, true, true, true, 0, false, false, *ATTACK_LR_CHECK_SPEED, false, false, false, false, false, *COLLISION_SHAPE_TYPE_SPHERE);
        }
    }
}

unsafe extern "C" fn zelda_dein_effect_move(agent: &mut L2CAgentBase) {
    let dein_type = WorkModule::get_int(agent.module_accessor, WEAPON_ZELDA_DEIN_INSTANCE_WORK_ID_INT_TYPE);
    if dein_type == DEIN_TYPE_DIFFUSION {
        if macros::is_excute(agent) {
            macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_diffusion_shot"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 1.0, false);
        }
    } else if dein_type == DEIN_TYPE_BIG {
        if macros::is_excute(agent) {
            macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_big_shot"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 1.0, false);
        }
    }
}

unsafe extern "C" fn zelda_dein_effect_tame(_agent: &mut L2CAgentBase) {}

unsafe extern "C" fn zelda_dein_s_game_move(_agent: &mut L2CAgentBase) {
}

unsafe extern "C" fn zelda_dein_s_effect_move(_agent: &mut L2CAgentBase) { 
}

unsafe extern "C" fn zelda_dein_s_sound_move(_agent: &mut L2CAgentBase) {
}

unsafe extern "C" fn zelda_dein_move_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    StatusModule::init_settings(
        weapon.module_accessor, 
        smash::app::SituationKind(*SITUATION_KIND_AIR), 
        *WEAPON_KINETIC_TYPE_NORMAL, 
        GROUND_CORRECT_KIND_KEEP.into(), 
        smash::app::GroundCliffCheckKind(0), 
        false, 
        *WEAPON_STATUS_WORK_KEEP_FLAG_ALL_FLAG, 
        *WEAPON_STATUS_WORK_KEEP_FLAG_ALL_INT, 
        *WEAPON_STATUS_WORK_KEEP_FLAG_ALL_FLOAT, 
        0
    );
    return 0.into();
}

pub fn install() {
    Agent::new("zelda_dein")
        .set_costume(marked_costumes())
        .status(Exec, *WEAPON_ZELDA_DEIN_STATUS_KIND_MOVE, zelda_dein_move_exec)
        .status(Main, *WEAPON_ZELDA_DEIN_STATUS_KIND_MOVE, zelda_dein_move_main)
        .status(Pre, *WEAPON_ZELDA_DEIN_STATUS_KIND_MOVE, zelda_dein_move_pre)
        .status(End, *WEAPON_ZELDA_DEIN_STATUS_KIND_MOVE, zelda_dein_move_end)
        .game_acmd("game_move", zelda_dein_game_move, Default)
        .effect_acmd("effect_move", zelda_dein_effect_move, Default)
        .effect_acmd("effect_tame", zelda_dein_effect_tame, Default)
        .install();
    Agent::new("zelda_dein_s")
        .set_costume(marked_costumes())
        .game_acmd("game_move", zelda_dein_s_game_move, Default)
        .effect_acmd("effect_move", zelda_dein_s_effect_move, Default)
        .sound_acmd("sound_move", zelda_dein_s_sound_move, Default)
        .install();
}