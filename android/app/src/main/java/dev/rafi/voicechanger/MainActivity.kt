package com.rafidev.voicechanger

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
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

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent { VoiceChangerApp() }
    }
}

@Composable
private fun VoiceChangerApp() {
    val isIndonesian = remember { mutableStateOf(true) }
    val isMonitoring = remember { mutableStateOf(false) }
    val title = if (isIndonesian.value) "RAFI DEV" else "RAFI DEV"
    val subtitle = if (isIndonesian.value) "Voice Changer" else "Voice Changer"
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
                        Text(title, color = Color(0xFF55D6E8), fontSize = 13.sp)
                        Text(subtitle, color = Color.White, fontSize = 28.sp)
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
                        Text(
                            if (isIndonesian.value) "Studio suara" else "Voice studio",
                            color = Color.White,
                            fontSize = 20.sp
                        )
                        Text(
                            if (isIndonesian.value) "Mesin efek Rust siap diintegrasikan." else "Rust effects engine ready for integration.",
                            color = Color(0xFFB6C8D8)
                        )
                        Spacer(Modifier.height(4.dp))
                        Button(onClick = { isMonitoring.value = !isMonitoring.value }) {
                            Text(
                                if (isMonitoring.value) {
                                    if (isIndonesian.value) "Hentikan" else "Stop"
                                } else {
                                    if (isIndonesian.value) "Mulai" else "Start"
                                }
                            )
                        }
                        Text(
                            if (isMonitoring.value) {
                                if (isIndonesian.value) "Tampilan demo aktif — audio belum diproses." else "Demo state active — audio is not processed yet."
                            } else {
                                if (isIndonesian.value) "Audio belum dimulai." else "Audio is idle."
                            },
                            color = Color(0xFF9DB1C5)
                        )
                    }
                }
                Text(
                    if (isIndonesian.value) "Preset awal" else "Starter presets",
                    color = Color.White,
                    fontSize = 18.sp
                )
                listOf("Clean", "Warm", "Radio", "Robot-like", "Cave", "Echo").forEach { preset ->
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
