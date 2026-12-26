package com.xstudio.app

import android.app.Application
import com.xstudio.app.data.AppLogger

class XStudioApp : Application() {
    override fun onCreate() {
        super.onCreate()
        AppLogger.info("App", "XStudio Android initialized")
    }
}
