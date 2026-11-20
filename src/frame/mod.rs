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

    // Stall during neutral & down b
    let boma = fighter.module_accessor;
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
    fighter.global_table[CHECK_SPECIAL_S_UNIQ].assign(&L2CValue::Ptr(zelda_check_special_s_uniq as *const () as _));
}

unsafe extern "C" fn zelda_check_special_s_uniq(fighter: &mut L2CFighterCommon) -> L2CValue {
    let is_air = fighter.global_table[SITUATION_KIND].get_i32() == *SITUATION_KIND_AIR;
    let is_used = WorkModule::is_flag(fighter.module_accessor, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_S_USED);
    (!(is_air && is_used)).into()
}

pub fn install() {
    Agent::new("zelda")
        .set_costume(marked_costumes())
        .on_start(zelda_on_start)
        .on_line(Main, zelda_frame)
        .install();
}
