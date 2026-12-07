//! The characters' button handlers that start the special-move scan:
//! each names its char's move list for one button (A14) and runs
//! special_move_scan. Generated from the listing (MOVI list,A14 / JR
//! special_move_scan).

use super::misc::special_move_scan;
use crate::ctx::Ctx;
use crate::Func;

macro_rules! scan {
    ($($name:ident $addr:literal $list:literal;)*) => {
        $(
            pub fn $name(c: &mut Ctx) {
                c.a[14] = c.movi($list);
                special_move_scan(c);
            }
        )*
        pub static FUNCS: &[Func] = &[$(Func { addr: $addr, name: stringify!($name), run: $name, cycles: 0 },)*];
    };
}

scan! {
    ermac_hk 0xFF9C_F620 0xFF9D_2840;
    ermac_lk 0xFF9C_F670 0xFF9D_2B20;
    ermac_hp 0xFF9C_F6C0 0xFF9D_2E20;
    ermac_lp 0xFF9C_F710 0xFF9D_2CA0;
    ermac_bl 0xFF9C_F760 0xFF9D_26C0;
    scorpion_hp 0xFF9C_F7B0 0xFF9D_A7C0;
    scorpion_lp 0xFF9C_F800 0xFF9D_AAA0;
    scorpion_bl 0xFF9C_F850 0xFF9D_AD80;
    scorpion_hk 0xFF9C_F8A0 0xFF9D_AF00;
    scorpion_lk 0xFF9C_F8F0 0xFF9D_B1E0;
    scorpion_run 0xFF9C_F940 0xFF9D_B360;
    reptile_hp 0xFF9C_F990 0xFF9D_B4E0;
    reptile_lp 0xFF9C_F9E0 0xFF9D_B920;
    reptile_bl 0xFF9C_FA30 0xFF9D_BD60;
    reptile_lk 0xFF9C_FA80 0xFF9D_C740;
    reptile_hk 0xFF9C_FAD0 0xFF9D_C1A0;
    kitana_lp 0xFF9C_FB20 0xFF9D_EB00;
    kitana_hp 0xFF9C_FB70 0xFF9D_EDE0;
    kitana_hk 0xFF9C_FBC0 0xFF9D_F220;
    kitana_lk 0xFF9C_FC10 0xFF9D_F500;
    kitana_run 0xFF9C_FC60 0xFF9D_F7E0;
    mileena_lk 0xFF9C_FCB0 0xFF9D_D140;
    mileena_hk 0xFF9C_FD00 0xFF9D_D420;
    mileena_hp 0xFF9C_FD50 0xFF9D_CB80;
    mileena_lp 0xFF9C_FDA0 0xFF9D_CE60;
    mileena_hp_up 0xFF9C_FDF0 0xFF9D_D700;
    jade_hp 0xFF9C_FE40 0xFF9D_D880;
    jade_lp 0xFF9C_FE90 0xFF9D_DB60;
    jade_run 0xFF9C_FEE0 0xFF9D_DFA0;
    jade_lk 0xFF9C_FF30 0xFF9D_E280;
    jade_hk 0xFF9C_FF80 0xFF9D_E6C0;
    sheeva_bl 0xFF9C_FFD0 0xFF9E_9820;
    sheeva_hk_up 0xFF9D_0020 0xFF9E_99A0;
    sheeva_lp 0xFF9D_0070 0xFF9E_9B20;
    sheeva_hk 0xFF9D_00C0 0xFF9E_9E00;
    sheeva_up 0xFF9D_0110 0xFF9E_A3C0;
    sheeva_hp 0xFF9D_0160 0xFF9E_A0E0;
    liukang_down 0xFF9D_01B0 0xFF9E_AF80;
    liukang_up 0xFF9D_0200 0xFF9E_B100;
    liukang_bl 0xFF9D_0250 0xFF9E_B280;
    liukang_lk 0xFF9D_02A0 0xFF9E_B400;
    liukang_hp 0xFF9D_02F0 0xFF9E_B9C0;
    liukang_lp 0xFF9D_0340 0xFF9E_BCC0;
    liukang_hk 0xFF9D_0390 0xFF9E_B6E0;
    liukang_lk_up 0xFF9D_03E0 0xFF9E_BB40;
    shangtsung_hp_up 0xFF9D_0430 0xFF9E_BE40;
    shangtsung_lp_up 0xFF9D_0480 0xFF9E_BFC0;
    shangtsung_lk_up 0xFF9D_04D0 0xFF9E_C580;
    shangtsung_run 0xFF9D_0520 0xFF9E_C700;
    shangtsung_hk 0xFF9D_0570 0xFF9E_CCA0;
    shangtsung_lk 0xFF9D_05C0 0xFF9E_E640;
    shang_up 0xFF9D_0610 0xFF9E_D240;
    shangtsung_hp 0xFF9D_07E0 0xFF9E_DDA0;
    kabal_up 0xFF9D_0880 0xFF9E_EA80;
    kabal_hk 0xFF9D_08D0 0xFF9E_EC00;
    kabal_bl 0xFF9D_0920 0xFF9E_F1C0;
    kabal_run 0xFF9D_0970 0xFF9E_F340;
    kabal_lk 0xFF9D_09C0 0xFF9E_EEE0;
    kabal_hp 0xFF9D_0A30 0xFF9E_F6D0;
    kabal_hp_up 0xFF9D_0A80 0xFF9E_E340;
    smoke_lk 0xFF9D_0AD0 0xFF9D_F960;
    smoke_up 0xFF9D_0B20 0xFF9E_11E0;
    smoke_down 0xFF9D_0B70 0xFF9E_1360;
    smoke_hk 0xFF9D_0BC0 0xFF9E_14E0;
    smoke_run 0xFF9D_0C10 0xFF9E_1AC0;
    smoke_lp 0xFF9D_0C60 0xFF9E_1940;
    kano_lp 0xFF9D_0FA0 0xFF9E_FC90;
    kano_hk 0xFF9D_0FF0 0xFF9E_F850;
    kano_lp_up 0xFF9D_1040 0xFF9E_1F20;
    sonya_down 0xFF9D_1090 0xFF9E_7050;
    sonya_run 0xFF9D_10E0 0xFF9E_71D0;
    sonya_lp_up 0xFF9D_1130 0xFF9E_74B0;
    sonya_lk 0xFF9D_1180 0xFF9E_7630;
    sonya_hp 0xFF9D_1340 0xFF9E_6D70;
    sindel_up 0xFF9D_1810 0xFF9E_3680;
    sindel_bl 0xFF9D_1860 0xFF9E_3D10;
    sindel_lp 0xFF9D_18B0 0xFF9E_3FF0;
    sindel_hp 0xFF9D_1C40 0xFF9E_3960;
    kunglao_lk 0xFF9D_1C90 0xFF9E_A540;
    kunglao_bl 0xFF9D_1CE0 0xFF9E_A820;
    kunglao_down 0xFF9D_1D30 0xFF9E_AC80;
    kunglao_hp 0xFF9D_1D80 0xFF9E_A9A0;
    kunglao_run 0xFF9D_1DD0 0xFF9E_AE00;
    button_run_up_common 0xFF9D_2670 0xFF9D_2FA0;
    jax_lk 0xFF9D_4340 0xFF9E_7FB0;
    jax_bl_up 0xFF9D_4650 0xFF9E_83F0;
    jax_lp_up 0xFF9D_46A0 0xFF9E_8570;
    jax_hp 0xFF9D_46F0 0xFF9E_77B0;
    jax_lp 0xFF9D_4740 0xFF9E_7CD0;
    jax_hk 0xFF9D_4790 0xFF9E_7B50;
    kano_hp 0xFF9D_4BA0 0xFF9E_1C40;
    kano_lk 0xFF9D_4BF0 0xFF9E_20A0;
    kano_hp_up 0xFF9D_4E00 0xFF9E_2380;
    nightwolf_bl 0xFF9D_4E50 0xFF9E_6330;
    nightwolf_down 0xFF9D_4EA0 0xFF9E_6610;
    nightwolf_hp 0xFF9D_4EF0 0xFF9E_6A70;
    nightwolf_hp_up 0xFF9D_4F40 0xFF9E_68F0;
    nightwolf_lp 0xFF9D_4F90 0xFF9E_6050;
    nightwolf_lk 0xFF9D_4FE0 0xFF9E_5ED0;
    nightwolf_hk 0xFF9D_5030 0xFF9E_6BF0;
    humansmoke_lp 0xFF9D_5080 0xFF9D_AAA0;
    humansmoke_hk 0xFF9D_50D0 0xFF9D_29A0;
    classicsz_hp 0xFF9D_5120 0xFF9E_42D0;
    classicsz_lp 0xFF9D_5170 0xFF9E_45B0;
    classicsz_lk 0xFF9D_51C0 0xFF9E_4890;
    classicsz_bl 0xFF9D_5210 0xFF9E_4B70;
    subzero_run 0xFF9D_5260 0xFF9E_4CF0;
    subzero_up 0xFF9D_52B0 0xFF9E_4FD0;
    subzero_hk 0xFF9D_5300 0xFF9E_5BF0;
    stryker_bl 0xFF9D_59A0 0xFF9E_86F0;
    stryker_lk 0xFF9D_59F0 0xFF9E_89D0;
    stryker_hk 0xFF9D_5A40 0xFF9E_8CC0;
    stryker_lp 0xFF9D_5A90 0xFF9E_8FA0;
    stryker_hp 0xFF9D_5AE0 0xFF9E_93E0;
    cyrax_up 0xFF9D_5B30 0xFF9E_2500;
    cyrax_down 0xFF9D_5B80 0xFF9E_3220;
    sektor_hk 0xFF9D_5BD0 0xFF9E_2AE0;
    sektor_bl 0xFF9D_5C20 0xFF9E_2C60;
    cyrax_run 0xFF9D_5C70 0xFF9E_33A0;
    cyrax_hp 0xFF9D_5CC0 0xFF9E_2F40;
    sektor_down 0xFF9D_6A90 0xFF9E_2680;
    sektor_up 0xFF9D_6AE0 0xFF9E_2960;
    cyrax_lk 0xFF9D_6D20 0xFF9D_A350;
}
