package com.litert.app

import android.app.Application
import timber.log.Timber

/**
 * 应用入口：负责全局一次性初始化。
 *
 * 当前职责：种植 Timber 日志树（Debug 构建使用 DebugTree）。
 */
class LiteRtApplication : Application() {

    override fun onCreate() {
        super.onCreate()
        if (BuildConfig.DEBUG) {
            Timber.plant(Timber.DebugTree())
        }
    }
}
