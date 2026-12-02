// Ported from Illuminate\Translation\MessageSelector::getPluralIndex (laravel/framework 13.x),
// which takes its rules from Zend Framework / Symfony. The locale lists are copied as they are.

/// The index of the plural form for `number` in `locale`: Laravel's `MessageSelector::getPluralIndex`.
/// Unknown locales use form `0`.
#[must_use]
#[allow(
    clippy::float_cmp,
    clippy::cast_possible_truncation,
    clippy::manual_range_contains,
    clippy::too_many_lines
)]
pub fn plural_index(locale: &str, number: f64) -> usize {
    let x = number.abs();
    // PHP's `(int) $number`.
    let n = x as i64;
    match locale {
        "az" | "az_AZ" | "bo" | "bo_CN" | "bo_IN" | "dz" | "dz_BT" | "id" | "id_ID" | "ja" | "ja_JP" | "jv" | "ka"
        | "ka_GE" | "km" | "km_KH" | "kn" | "kn_IN" | "ko" | "ko_KR" | "ms" | "ms_MY" | "th" | "th_TH" | "tr"
        | "tr_CY" | "tr_TR" | "vi" | "vi_VN" | "zh" | "zh_CN" | "zh_HK" | "zh_SG" | "zh_TW" => 0,
        "af" | "af_ZA" | "bn" | "bn_BD" | "bn_IN" | "bg" | "bg_BG" | "ca" | "ca_AD" | "ca_ES" | "ca_FR" | "ca_IT"
        | "da" | "da_DK" | "de" | "de_AT" | "de_BE" | "de_CH" | "de_DE" | "de_LI" | "de_LU" | "el" | "el_CY"
        | "el_GR" | "en" | "en_AG" | "en_AU" | "en_BW" | "en_CA" | "en_DK" | "en_GB" | "en_HK" | "en_IE" | "en_IN"
        | "en_NG" | "en_NZ" | "en_PH" | "en_SG" | "en_US" | "en_ZA" | "en_ZM" | "en_ZW" | "eo" | "eo_US" | "es"
        | "es_AR" | "es_BO" | "es_CL" | "es_CO" | "es_CR" | "es_CU" | "es_DO" | "es_EC" | "es_ES" | "es_GT"
        | "es_HN" | "es_MX" | "es_NI" | "es_PA" | "es_PE" | "es_PR" | "es_PY" | "es_SV" | "es_US" | "es_UY"
        | "es_VE" | "et" | "et_EE" | "eu" | "eu_ES" | "eu_FR" | "fa" | "fa_IR" | "fi" | "fi_FI" | "fo" | "fo_FO"
        | "fur" | "fur_IT" | "fy" | "fy_DE" | "fy_NL" | "gl" | "gl_ES" | "gu" | "gu_IN" | "ha" | "ha_NG" | "he"
        | "he_IL" | "hu" | "hu_HU" | "is" | "is_IS" | "it" | "it_CH" | "it_IT" | "ku" | "ku_TR" | "lb" | "lb_LU"
        | "ml" | "ml_IN" | "mn" | "mn_MN" | "mr" | "mr_IN" | "nah" | "nb" | "nb_NO" | "ne" | "ne_NP" | "nl"
        | "nl_AW" | "nl_BE" | "nl_NL" | "nn" | "nn_NO" | "no" | "om" | "om_ET" | "om_KE" | "or" | "or_IN" | "pa"
        | "pa_IN" | "pa_PK" | "pap" | "pap_AN" | "pap_AW" | "pap_CW" | "ps" | "ps_AF" | "pt" | "pt_BR" | "pt_PT"
        | "so" | "so_DJ" | "so_ET" | "so_KE" | "so_SO" | "sq" | "sq_AL" | "sq_MK" | "sv" | "sv_FI" | "sv_SE" | "sw"
        | "sw_KE" | "sw_TZ" | "ta" | "ta_IN" | "ta_LK" | "te" | "te_IN" | "tk" | "tk_TM" | "ur" | "ur_IN" | "ur_PK"
        | "zu" | "zu_ZA" => usize::from(x != 1.0),
        "am" | "am_ET" | "bh" | "fil" | "fil_PH" | "fr" | "fr_BE" | "fr_CA" | "fr_CH" | "fr_FR" | "fr_LU" | "gun"
        | "hi" | "hi_IN" | "hy" | "hy_AM" | "ln" | "ln_CD" | "mg" | "mg_MG" | "nso" | "nso_ZA" | "ti" | "ti_ER"
        | "ti_ET" | "wa" | "wa_BE" | "xbr" => usize::from(!(x == 0.0 || x == 1.0)),
        "be" | "be_BY" | "bs" | "bs_BA" | "hr" | "hr_HR" | "ru" | "ru_RU" | "ru_UA" | "sr" | "sr_ME" | "sr_RS"
        | "uk" | "uk_UA" => {
            if n % 10 == 1 && n % 100 != 11 {
                0
            } else if n % 10 >= 2 && n % 10 <= 4 && (n % 100 < 10 || n % 100 >= 20) {
                1
            } else {
                2
            }
        }
        "cs" | "cs_CZ" | "sk" | "sk_SK" => {
            if x == 1.0 {
                0
            } else if (2.0..=4.0).contains(&x) {
                1
            } else {
                2
            }
        }
        "ga" | "ga_IE" => {
            if x == 1.0 {
                0
            } else if x == 2.0 {
                1
            } else {
                2
            }
        }
        "lt" | "lt_LT" => {
            if n % 10 == 1 && n % 100 != 11 {
                0
            } else if n % 10 >= 2 && (n % 100 < 10 || n % 100 >= 20) {
                1
            } else {
                2
            }
        }
        "sl" | "sl_SI" => {
            if n % 100 == 1 {
                0
            } else if n % 100 == 2 {
                1
            } else if n % 100 == 3 || n % 100 == 4 {
                2
            } else {
                3
            }
        }
        "mk" | "mk_MK" => usize::from(n % 10 != 1),
        "mt" | "mt_MT" => {
            if x == 1.0 {
                0
            } else if x == 0.0 || (n % 100 > 1 && n % 100 < 11) {
                1
            } else if n % 100 > 10 && n % 100 < 20 {
                2
            } else {
                3
            }
        }
        "lv" | "lv_LV" => {
            if x == 0.0 {
                0
            } else if n % 10 == 1 && n % 100 != 11 {
                1
            } else {
                2
            }
        }
        "pl" | "pl_PL" => {
            if x == 1.0 {
                0
            } else if n % 10 >= 2 && n % 10 <= 4 && (n % 100 < 12 || n % 100 > 14) {
                1
            } else {
                2
            }
        }
        "cy" | "cy_GB" => {
            if x == 1.0 {
                0
            } else if x == 2.0 {
                1
            } else if x == 8.0 || x == 11.0 {
                2
            } else {
                3
            }
        }
        "ro" | "ro_RO" => {
            if x == 1.0 {
                0
            } else if x == 0.0 || (n % 100 > 0 && n % 100 < 20) {
                1
            } else {
                2
            }
        }
        "ar" | "ar_AE" | "ar_BH" | "ar_DZ" | "ar_EG" | "ar_IN" | "ar_IQ" | "ar_JO" | "ar_KW" | "ar_LB" | "ar_LY"
        | "ar_MA" | "ar_OM" | "ar_QA" | "ar_SA" | "ar_SD" | "ar_SS" | "ar_SY" | "ar_TN" | "ar_YE" => {
            if x == 0.0 {
                0
            } else if x == 1.0 {
                1
            } else if x == 2.0 {
                2
            } else if n % 100 >= 3 && n % 100 <= 10 {
                3
            } else if n % 100 >= 11 && n % 100 <= 99 {
                4
            } else {
                5
            }
        }
        _ => 0,
    }
}
