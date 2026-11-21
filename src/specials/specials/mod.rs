use super::*;

// ACMD
unsafe extern "C" fn zelda_game_specialsstart(agent: &mut L2CAgentBase) {
    macros::FT_MOTION_RATE(agent, 0.4);
    frame(agent.lua_state_agent, 15.0);
    macros::FT_MOTION_RATE(agent, 1.333);
    if macros::is_excute(agent) {
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 9.0, 38, 85, 0, 50, 5.5, 0.0, 8.0, 4.0, Some(0.0), Some(8.0), Some(-2.0), 1.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_BODY);
    }
    frame(agent.lua_state_agent, 18.0);
    if macros::is_excute(agent) {
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 7.5, 38, 85, 0, 50, 5.5, 0.0, 8.0, 4.0, Some(0.0), Some(8.0), Some(-2.0), 1.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_BODY);
    }
    frame(agent.lua_state_agent, 21.0);
    if macros::is_excute(agent) {
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 6.0, 38, 85, 0, 50, 5.5, 0.0, 8.0, 4.0, Some(0.0), Some(8.0), Some(-2.0), 1.2, 1.0, *ATTACK_SETOFF_KIND_ON, *ATTACK_LR_CHECK_F, false, 0, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_M, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_BODY);
    }
    frame(agent.lua_state_agent, 24.0);
    macros::FT_MOTION_RATE(agent, 0.37);
    if macros::is_excute(agent) {
        AttackModule::clear_all(agent.module_accessor);
        let lr = PostureModule::lr(agent.module_accessor);
        sv_kinetic_energy!(set_speed, agent, *FIGHTER_KINETIC_ENERGY_ID_STOP, 1.5 * lr, 0.0);
    }
    frame(agent.lua_state_agent, 38.0);
    if macros::is_excute(agent) {
        CancelModule::enable_cancel(agent.module_accessor);
    }
}

unsafe extern "C" fn zelda_effect_specialsstart(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), -3, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_din_start"), Hash40::new("havel"), 0, 0, 0, 0, 0, 0, 1, true);
        macros::FLASH(agent, 1, 1, 1, 0.588);
    }
    frame(agent.lua_state_agent, 2.0);
    if macros::is_excute(agent) {
        macros::FLASH(agent, 1, 0.275, 0, 0.784);
        macros::FLASH_FRM(agent, 12, 1, 0.275, 0, 0);
    }
    frame(agent.lua_state_agent, 14.0);
    if macros::is_excute(agent) {
        macros::COL_NORMAL(agent);
    }
}

unsafe extern "C" fn zelda_effect_specialairsstart(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_action_smoke_h"), Hash40::new("top"), -3, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
        macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_din_start"), Hash40::new("havel"), 0, 0, 0, 0, 0, 0, 1, true);
        macros::FLASH(agent, 1, 1, 1, 0.588);
    }
    frame(agent.lua_state_agent, 2.0);
    if macros::is_excute(agent) {
        macros::FLASH(agent, 1, 0.275, 0, 0.784);
        macros::FLASH_FRM(agent, 12, 1, 0.275, 0, 0);
    }
    frame(agent.lua_state_agent, 14.0);
    if macros::is_excute(agent) {
        macros::COL_NORMAL(agent);
    }
}

unsafe extern "C" fn zelda_effect_specialszip(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 12.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("sys_smash_flash_s"), Hash40::new("top"), 0, 10, 0, 0, 0, 0, 1.2, 0, 0, 0, 0, 0, 0, true);
    }
    frame(agent.lua_state_agent, 15.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_spead_shot"), Hash40::new("top"), 0, 8, 2, 0, 90, 0, 2.0, true);
        macros::EFFECT_FOLLOW(agent, Hash40::new("sys_attack_speedline"), Hash40::new("top"), 0, 8, -4, 0, 0, 0, 1.1, true);
        macros::LANDING_EFFECT(agent, Hash40::new("sys_dash_smoke"), Hash40::new("top"), -2, 0, 0, 0, 0, 0, 0.8, 0, 0, 0, 0, 0, 0, false);
    }
    frame(agent.lua_state_agent, 24.0);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("sys_attack_speedline"), false, true);
        macros::EFFECT_OFF_KIND(agent, Hash40::new("phosphora_spead_shot"), false, true);
    }
}

unsafe extern "C" fn zelda_sound_specialszip(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 15.0);
    if macros::is_excute(agent) {
        macros::PLAY_SEQUENCE(agent, Hash40::new("seq_zelda_rnd_attack"));
        macros::PLAY_SE(agent, Hash40::new("se_zelda_attackhard_l01"));
    }
}

unsafe extern "C" fn zelda_game_specialsend(agent: &mut L2CAgentBase) {
    if WorkModule::get_int(agent.module_accessor, FIGHTER_ZELDA_INSTANCE_WORK_ID_INT_DEIN_TYPE) == DEIN_TYPE_BIG {
        macros::FT_MOTION_RATE(agent, 1.0);
    } else {
        macros::FT_MOTION_RATE(agent, 0.9);
    }
}

unsafe extern "C" fn zelda_effect_specialsend(_agent: &mut L2CAgentBase) {}

// STATUS
unsafe extern "C" fn zelda_specialsend_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    fighter.sub_shift_status_main(L2CValue::Ptr(zelda_specialsend_main_loop as *const () as _))
}

unsafe extern "C" fn zelda_specialsend_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if CancelModule::is_enable_cancel(boma) {
        if fighter.sub_wait_ground_check_common(false.into()).get_bool()
        || fighter.sub_air_check_fall_common().get_bool() {
            return 1.into();
        }
    }

    let is_ground = fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND;
    if MotionModule::is_end(boma) {
        if is_ground {
            fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
        } else {
            fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        }
        return 0.into();
    }

    let is_changing = StatusModule::is_changing(boma);
    if is_changing || StatusModule::is_situation_changed(boma) {
        if is_ground {
            KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
            GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP_ATTACK));
        } else {
            KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_AIR_STOP);
            sv_kinetic_energy!(set_brake, fighter, *FIGHTER_KINETIC_ENERGY_ID_STOP, SHOT_AIR_BRAKE_X, 0.0);
            GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
        }
        if is_changing {
            let motion = if is_ground { Hash40::new("special_s_end") } else { Hash40::new("special_air_s_end") };
            MotionModule::change_motion(boma, motion, 0.0, 1.0, false, 0.0, false, false);
        }
    }

    return 0.into();
}

unsafe extern "C" fn zelda_specials_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    PostureModule::set_stick_lr(boma, 0.0);
    PostureModule::update_rot_y_lr(boma);
    let motion = if fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND { Hash40::new("special_s_start") } else { Hash40::new("special_air_s_start") };
    MotionModule::change_motion(boma, motion, 0.0, 1.0, false, 0.0, false, false);
    fighter.sub_shift_status_main(L2CValue::Ptr(zelda_specials_main_loop as *const () as _))
}

unsafe extern "C" fn zelda_specials_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    if CancelModule::is_enable_cancel(boma) {
        WorkModule::unable_transition_term(boma, *FIGHTER_STATUS_TRANSITION_TERM_ID_CONT_SPECIAL_S);
        if fighter.sub_wait_ground_check_common(false.into()).get_bool()
        || fighter.sub_air_check_fall_common().get_bool() {
            return 1.into();
        }
    }

    let is_ground = fighter.global_table[SITUATION_KIND] == *SITUATION_KIND_GROUND;
    if MotionModule::is_end(boma) {
        if is_ground {
            fighter.change_status(FIGHTER_STATUS_KIND_WAIT.into(), false.into());
        } else {
            fighter.change_status(FIGHTER_STATUS_KIND_FALL.into(), false.into());
        }
        return 0.into();
    }

    let frame = MotionModule::frame(boma);
    if StatusModule::is_changing(boma) || StatusModule::is_situation_changed(boma) {
        if is_ground {
            KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_GROUND_STOP);
            GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_GROUND_CLIFF_STOP_ATTACK));
            fighter.sub_fighter_cliff_check(GROUND_CLIFF_CHECK_KIND_NONE.into());
        } else {
            KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_AIR_STOP);
            sv_kinetic_energy!(set_brake, fighter, *FIGHTER_KINETIC_ENERGY_ID_STOP, SHOT_AIR_BRAKE_X, 0.0);
            GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
            fighter.sub_fighter_cliff_check(GROUND_CLIFF_CHECK_KIND_ON_DROP_BOTH_SIDES.into());

            if frame < SPECIAL_S_BURST_END_FRAME {
                sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY, 0.0);
            }
        }
    }

    // Once per airtime
    if !is_ground {
        WorkModule::on_flag(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLAG_SPECIAL_S_USED);
        if frame < SPECIAL_S_BURST_END_FRAME {
            KineticModule::unable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
        } else {
            KineticModule::enable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
        }
    }
    if frame >= SPECIAL_S_BURST_START_FRAME
    && frame < SPECIAL_S_BURST_END_FRAME {
        sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_STOP, SPECIAL_S_BURST_SPEED * PostureModule::lr(boma), 0.0);
    }

    if fighter.sub_transition_group_check_air_cliff().get_bool() {
        return 1.into();
    }

    return 0.into();
}

unsafe extern "C" fn zelda_specials_pre(fighter: &mut L2CFighterCommon) -> L2CValue {
    StatusModule::init_settings(
        fighter.module_accessor, 
        smash::app::SituationKind(*SITUATION_KIND_NONE),  
        *FIGHTER_KINETIC_TYPE_UNIQ, 
        GROUND_CORRECT_KIND_KEEP.into(), 
        smash::app::GroundCliffCheckKind(*GROUND_CLIFF_CHECK_KIND_NONE), 
        true, 
        FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLAG.into(), 
        *FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_INT, 
        FIGHTER_STATUS_WORK_KEEP_FLAG_NONE_FLOAT.into(), 
        0
    );
    FighterStatusModuleImpl::set_fighter_status_data(
        fighter.module_accessor, 
        false, 
        *FIGHTER_TREADED_KIND_NO_REAC, 
        false, 
        false, 
        false, 
        (*FIGHTER_LOG_MASK_FLAG_ATTACK_KIND_SPECIAL_S | *FIGHTER_LOG_MASK_FLAG_ACTION_CATEGORY_ATTACK | *FIGHTER_LOG_MASK_FLAG_ACTION_TRIGGER_ON | *FIGHTER_LOG_MASK_FLAG_SHOOT) as u64, 
        FIGHTER_STATUS_ATTR_START_TURN.into(), 
        FIGHTER_POWER_UP_ATTACK_BIT_SPECIAL_S.into(), 
        0
    );
    return 0.into();
}

pub fn install() {
    Agent::new("zelda")
        .set_costume(marked_costumes())
        .game_acmd("game_specialsstart", zelda_game_specialsstart, Default)
        .game_acmd("game_specialairsstart", zelda_game_specialsstart, Default)
        .effect_acmd("effect_specialsstart", zelda_effect_specialsstart, Default)
        .effect_acmd("effect_specialairsstart", zelda_effect_specialairsstart, Default)
        .effect_acmd("effect_specialszip", zelda_effect_specialszip, Default)
        .sound_acmd("sound_specialszip", zelda_sound_specialszip, Default)
        .game_acmd("game_specialsend", zelda_game_specialsend, Default)
        .game_acmd("game_specialairsend", zelda_game_specialsend, Default)
        .effect_acmd("effect_specialsend", zelda_effect_specialsend, Default)
        .effect_acmd("effect_specialairsend", zelda_effect_specialsend, Default)
        .status(Main, *FIGHTER_ZELDA_STATUS_KIND_SPECIAL_S_END, zelda_specialsend_main)
        .status(Main, *FIGHTER_STATUS_KIND_SPECIAL_S, zelda_specials_main)
        .status(Pre, *FIGHTER_STATUS_KIND_SPECIAL_S, zelda_specials_pre)
        .install();
}