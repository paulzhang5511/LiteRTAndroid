// Top-level build file where you can add configuration options common to all sub-projects/modules.
plugins {
    alias(libs.plugins.android.application) apply false
    alias(libs.plugins.kotlin.compose) apply false
    // Navigation3 路由键依赖 @Serializable，需在根工程声明插件版本
    alias(libs.plugins.kotlin.serialization) apply false
}