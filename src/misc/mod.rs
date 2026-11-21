use super::*;

unsafe extern "C" fn zelda_effect_appealhil(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 7.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_throw_trace"), Hash40::new("haver"), 0, 0, 1, 0, 0, 0, 0.5, true);
    }
}

unsafe extern "C" fn zelda_effect_appealhir(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 7.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_throw_trace"), Hash40::new("haver"), 0, 0, 1, 0, 0, 0, 0.5, true);
    }
}

unsafe extern "C" fn zelda_effect_appealsl(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 5.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_appeal_s_fire"), Hash40::new("top"), 5.5, 14.2, 0.8, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn zelda_effect_appealsr(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 5.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_appeal_s_fire"), Hash40::new("top"), -5.5, 14.2, 0.8, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn zelda_effect_entryl(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("phosphora_entry"), Hash40::new("top"), 0, 0, 0, 0, 150, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn zelda_effect_entryr(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("phosphora_entry"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, true);
    }
}

unsafe extern "C" fn zelda_effect_win1(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_win1"), Hash40::new("handr"), 2, 0, 0.15, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn zelda_effect_win1wait(agent: &mut L2CAgentBase) {
    loop {
        if macros::is_excute(agent) {
            macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_smash_hi_flash"), Hash40::new("handr"), 2.2, -0.3, 0.15, 0, 0, 0, 0.1, true);
        }
        wait(agent.lua_state_agent, 24.0);
    }
}

unsafe extern "C" fn zelda_effect_win2(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_win2"), Hash40::new("haver"), -0.4, 0, 1, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn zelda_effect_win3(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 20.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_phantom_aura"), Hash40::new("havel"), 0, 0, 0.5, 0, 0, 0, 0.3, true);
        macros::LAST_EFFECT_SET_RATE(agent, 1.5);
    }
    frame(agent.lua_state_agent, 40.0);
    if macros::is_excute(agent) {
        macros::EFFECT_OFF_KIND(agent, Hash40::new("phosphora_phantom_aura"), false, true);
    }
}

pub fn install() {
    Agent::new("zelda")
        .set_costume(marked_costumes())
        .effect_acmd("effect_appealhil", zelda_effect_appealhil, Default)
        .effect_acmd("effect_appealhir", zelda_effect_appealhir, Default)
        .effect_acmd("effect_appealsl", zelda_effect_appealsl, Default)
        .effect_acmd("effect_appealsr", zelda_effect_appealsr, Default)
        .effect_acmd("effect_entryl", zelda_effect_entryl, Default)
        .effect_acmd("effect_entryr", zelda_effect_entryr, Default)
        .effect_acmd("effect_win1", zelda_effect_win1, Default)
        .effect_acmd("effect_win1wait", zelda_effect_win1wait, Default)
        .effect_acmd("effect_win2", zelda_effect_win2, Default)
        .effect_acmd("effect_win3", zelda_effect_win3, Default)
        .install();
}
