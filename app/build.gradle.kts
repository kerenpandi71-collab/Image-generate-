plugins {
    id("com.android.application")
}

android {
    namespace = "com.example.avatarstudio"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.example.avatarstudio"
        minSdk = 29
        targetSdk = 35
        versionCode = 3
        versionName = "0.3.0"
    }

    packaging {
        jniLibs {
            useLegacyPackaging = true
        }
    }
}
