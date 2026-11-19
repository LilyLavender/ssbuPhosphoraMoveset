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

    // Stall during neutral & down b
    let boma = fighter.module_accessor;
    let is_air = fighter.global_table[SITUATION_KIND].get_i32() == *SITUATION_KIND_AIR;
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

pub fn install() {
    Agent::new("zelda")
        .set_costume(marked_costumes())
        .on_line(Main, zelda_frame)
        .install();
}
