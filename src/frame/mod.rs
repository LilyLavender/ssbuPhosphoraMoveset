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
}

pub fn install() {
    Agent::new("zelda")
        .set_costume(marked_costumes())
        .on_line(Main, zelda_frame)
        .install();
}
