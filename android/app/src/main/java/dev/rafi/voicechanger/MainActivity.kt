package com.rafidev.voicechanger

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.ContextCompat
import com.rafidev.voicechanger.audio.AudioMonitorService

class MainActivity : ComponentActivity() {
    private val monitoring = mutableStateOf(false)

    private val microphonePermission = registerForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) { granted ->
        if (granted) startMonitoring()
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            VoiceChangerApp(
                isMonitoring = monitoring.value,
                onToggleMonitoring = {
                    if (monitoring.value) stopMonitoring()
                    else if (ContextCompat.checkSelfPermission(this, Manifest.permission.RECORD_AUDIO)
                        == PackageManager.PERMISSION_GRANTED) startMonitoring()
                    else microphonePermission.launch(Manifest.permission.RECORD_AUDIO)
                }
            )
        }
    }

    private fun startMonitoring() {
        val intent = Intent(this, AudioMonitorService::class.java)
        ContextCompat.startForegroundService(this, intent)
        monitoring.value = true
    }

    private fun stopMonitoring() {
        stopService(Intent(this, AudioMonitorService::class.java))
        monitoring.value = false
    }

    override fun onDestroy() {
        if (isFinishing) stopMonitoring()
        super.onDestroy()
    }
}

@Composable
private fun VoiceChangerApp(isMonitoring: Boolean, onToggleMonitoring: () -> Unit) {
    val isIndonesian = remember { mutableStateOf(true) }
    MaterialTheme(colorScheme = darkColorScheme(
        primary = Color(0xFF55D6E8),
        background = Color(0xFF07111F),
        surface = Color(0xFF101E30)
    )) {
        Surface(modifier = Modifier.fillMaxSize(), color = Color(0xFF07111F)) {
            Column(
                modifier = Modifier.fillMaxSize().padding(22.dp),
                verticalArrangement = Arrangement.spacedBy(18.dp)
            ) {
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                    Column {
                        Text("RAFI DEV", color = Color(0xFF55D6E8), fontSize = 13.sp)
                        Text("Voice Changer", color = Color.White, fontSize = 28.sp)
                    }
                    Button(onClick = { isIndonesian.value = !isIndonesian.value }) {
                        Text(if (isIndonesian.value) "ID" else "EN")
                    }
                }
                Surface(
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(26.dp),
                    color = Color(0xCC14263A)
                ) {
                    Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        Text(if (isIndonesian.value) "Studio suara" else "Voice studio",
                            color = Color.White, fontSize = 20.sp)
                        Text(
                            if (isIndonesian.value) "Mikrofon diproses oleh engine DSP Rust dan diputar untuk monitoring."
                            else "Microphone audio is processed by the Rust DSP engine and played for monitoring.",
                            color = Color(0xFFB6C8D8)
                        )
                        Spacer(Modifier.height(4.dp))
                        Button(onClick = onToggleMonitoring) {
                            Text(if (isMonitoring) {
                                if (isIndonesian.value) "Hentikan monitoring" else "Stop monitoring"
                            } else {
                                if (isIndonesian.value) "Mulai monitoring" else "Start monitoring"
                            })
                        }
                        Text(
                            if (isMonitoring) {
                                if (isIndonesian.value) "Monitoring aktif. Gunakan earphone untuk mencegah feedback."
                                else "Monitoring active. Use headphones to prevent feedback."
                            } else {
                                if (isIndonesian.value) "Monitoring belum aktif."
                                else "Monitoring is stopped."
                            },
                            color = Color(0xFF9DB1C5)
                        )
                    }
                }
                Text(if (isIndonesian.value) "Preset efek" else "Effect presets",
                    color = Color.White, fontSize = 18.sp)
                listOf("Clean", "Warm", "Radio", "Robot", "Cave", "Echo").forEach { preset ->
                    Surface(
                        modifier = Modifier.fillMaxWidth(),
                        shape = RoundedCornerShape(16.dp),
                        color = Color(0xFF102238)
                    ) {
                        Text(preset, modifier = Modifier.padding(16.dp), color = Color(0xFFDCEAF5))
                    }
                }
            }
        }
    }
}
