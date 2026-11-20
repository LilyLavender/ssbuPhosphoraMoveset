use super::*;

unsafe extern "C" fn zelda_frame(fighter: &mut L2CFighterCommon) {
    let status_kind = StatusModule::status_kind(fighter.module_accessor);

    // Up smash cancel helper
    if status_kind != *FIGHTER_STATUS_KIND_ATTACK_HI4 
    && status_kind != *FIGHTER_STATUS_KIND_ATTACK_AIR {
        WorkModule::off_flag(fighter.module_accessor, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_ATTACK_HI_4_CANCEL);
    }

    // Jab aerial helper
    if status_kind != *FIGHTER_STATUS_KIND_ATTACK
    && status_kind != *FIGHTER_STATUS_KIND_ATTACK_AIR {
        WorkModule::off_flag(fighter.module_accessor, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_ATTACK_11_AERIAL);
    }

    // Side b once per airtime
    let is_damage = (*FIGHTER_STATUS_KIND_DAMAGE..=*FIGHTER_STATUS_KIND_DAMAGE_FALL).contains(&status_kind);
    let is_air = fighter.global_table[SITUATION_KIND].get_i32() == *SITUATION_KIND_AIR;
    if !is_air || is_damage {
        WorkModule::off_flag(fighter.module_accessor, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_S_USED);
    } else if WorkModule::is_flag(fighter.module_accessor, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_S_USED) {
        WorkModule::unable_transition_term(fighter.module_accessor, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_S);
    }

    // Up b twice per airtime
    let boma = fighter.module_accessor;
    let in_special_hi = status_kind == *FIGHTER_STATUS_KIND_SPECIAL_HI
                     || status_kind == *FIGHTER_ZELDA_STATUS_KIND_SPECIAL_HI_2
                     || status_kind == *FIGHTER_ZELDA_STATUS_KIND_SPECIAL_HI_3;
    if status_kind == *FIGHTER_STATUS_KIND_SPECIAL_HI {
        if !WorkModule::is_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_START) {
            WorkModule::on_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_START);
            WorkModule::off_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_SCALED);
            if WorkModule::is_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_USED_1) {
                WorkModule::on_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_USED_2);
            } else {
                WorkModule::on_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_USED_1);
            }
        }
    } else {
        WorkModule::off_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_START);
    }
    // Mul distance travelled
    if in_special_hi {
        WorkModule::on_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_ACTIVE);
        if status_kind == *FIGHTER_ZELDA_STATUS_KIND_SPECIAL_HI_2
        && !WorkModule::is_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_SCALED) {
            let energy = KineticModule::get_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_STOP) as *mut smash::app::KineticEnergy;
            let speed_x = lua_bind::KineticEnergy::get_speed_x(energy);
            let speed_y = lua_bind::KineticEnergy::get_speed_y(energy);
            if speed_x.abs() + speed_y.abs() > 0.1 {
                let frames = WorkModule::get_int(boma, *FIGHTER_ZELDA_STATUS_SPECIAL_HI_WORK_INT_FRAME);
                let mut speed_mul = SPECIAL_HI_TRAVEL_MUL;
                if frames > 2 {
                    let new_frames = ((frames as f32 * SPECIAL_HI_TRAVEL_FRAME_MUL).round() as i32).max(1);
                    WorkModule::set_int(boma, new_frames, *FIGHTER_ZELDA_STATUS_SPECIAL_HI_WORK_INT_FRAME);
                    speed_mul = SPECIAL_HI_TRAVEL_MUL * frames as f32 / new_frames as f32;
                }
                sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_STOP, speed_x * speed_mul, speed_y * speed_mul);
                WorkModule::on_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_SCALED);
            }
        }
    } else {
        if WorkModule::is_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_ACTIVE) {
            // Kill effects
            WorkModule::off_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_ACTIVE);
            EffectModule::kill_kind(boma, Hash40::new("eleka_spead_shot"), false, true);
        }
        if fighter.global_table[SITUATION_KIND].get_i32() != *SITUATION_KIND_AIR || is_damage {
            WorkModule::off_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_USED_1);
            WorkModule::off_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_USED_2);
        } else if status_kind == *FIGHTER_STATUS_KIND_FALL_SPECIAL
        && StatusModule::prev_status_kind(boma, 0) == *FIGHTER_ZELDA_STATUS_KIND_SPECIAL_HI_3
        && !WorkModule::is_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_USED_2) {
            let jump_count_max = WorkModule::get_int(boma, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT_MAX);
            WorkModule::set_int(boma, jump_count_max, *FIGHTER_INSTANCE_WORK_ID_INT_JUMP_COUNT);
            let stick_x = ControlModule::get_stick_x(boma);
            let stick_y = ControlModule::get_stick_y(boma);
            let next_status = if (stick_x * stick_x + stick_y * stick_y).sqrt() >= SPECIAL_HI_CHAIN_STICK { *FIGHTER_STATUS_KIND_SPECIAL_HI } else { *FIGHTER_STATUS_KIND_FALL };
            StatusModule::change_status_request_from_script(boma, next_status, false);
        }
    }

    // Stall during neutral & down b
    if !is_air {
        WorkModule::off_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SHOT_STALL_USED);
    }
    let in_shot = status_kind == *FIGHTER_STATUS_KIND_SPECIAL_N || status_kind == *FIGHTER_STATUS_KIND_SPECIAL_LW;
    let in_shot_end = status_kind == *FIGHTER_ZELDA_STATUS_KIND_SPECIAL_S_END && MotionModule::frame(boma) < SHOT_STALL_END_FRAME;
    let was_stall = WorkModule::is_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SHOT_STALL);
    let can_stall = was_stall || (in_shot && !WorkModule::is_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SHOT_STALL_USED));
    if is_air && (in_shot || in_shot_end) && can_stall {
        WorkModule::on_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SHOT_STALL);
        WorkModule::on_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SHOT_STALL_USED);
        KineticModule::unable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    } else if was_stall {
        WorkModule::off_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SHOT_STALL);
        if is_air {
            KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
            sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0);
        }
    }
}

// Agent init
unsafe extern "C" fn zelda_on_start(fighter: &mut L2CFighterCommon) {
    fighter.global_table[CHECK_SPECIAL_HI_UNIQ].assign(&L2CValue::Ptr(zelda_check_special_hi_uniq as *const () as _));
    fighter.global_table[CHECK_SPECIAL_S_UNIQ].assign(&L2CValue::Ptr(zelda_check_special_s_uniq as *const () as _));
}

unsafe extern "C" fn zelda_check_special_s_uniq(fighter: &mut L2CFighterCommon) -> L2CValue {
    let is_air = fighter.global_table[SITUATION_KIND].get_i32() == *SITUATION_KIND_AIR;
    let is_used = WorkModule::is_flag(fighter.module_accessor, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_S_USED);
    (!(is_air && is_used)).into()
}

unsafe extern "C" fn zelda_check_special_hi_uniq(fighter: &mut L2CFighterCommon) -> L2CValue {
    let is_air = fighter.global_table[SITUATION_KIND].get_i32() == *SITUATION_KIND_AIR;
    let is_used = WorkModule::is_flag(fighter.module_accessor, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_HI_USED_2);
    (!(is_air && is_used)).into()
}

pub fn install() {
    Agent::new("zelda")
        .set_costume(marked_costumes())
        .on_start(zelda_on_start)
        .on_line(Main, zelda_frame)
        .install();
}
