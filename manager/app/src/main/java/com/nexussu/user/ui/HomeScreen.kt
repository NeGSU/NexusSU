package com.nexussu.user.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import com.nexussu.user.core.NexusCli
import com.nexussu.user.core.NexusStatus
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

@Composable
fun HomeScreen() {
    val context = LocalContext.current
    var status by remember { mutableStateOf<NexusStatus?>(null) }
    var statusError by remember { mutableStateOf<String?>(null) }
    var modules by remember { mutableStateOf<List<String>>(emptyList()) }

    LaunchedEffect(Unit) {
        withContext(Dispatchers.IO) {
            NexusCli.status(context)
                .onSuccess { status = it }
                .onFailure { statusError = it.message }
            NexusCli.moduleList(context)
                .onSuccess { modules = it }
        }
    }

    Column(modifier = Modifier.fillMaxWidth()) {
        TopAppBar(title = { Text("NexusSU") })

        Card(modifier = Modifier.fillMaxWidth().padding(16.dp)) {
            Column(modifier = Modifier.padding(16.dp)) {
                when {
                    statusError != null -> Text("Tidak bisa menghubungi nexusd: $statusError")
                    status == null -> CircularProgressIndicator()
                    status!!.active -> {
                        Text("Status: Aktif")
                        Text("Versi kernel: ${status!!.version}")
                        Text(status!!.detail)
                    }
                    status!!.isError -> {
                        Text("Status: Error")
                        Text(status!!.detail)
                    }
                    else -> {
                        Text("Status: Tidak aktif")
                        Text(status!!.detail)
                        Text("Modul kernel belum tersedia di versi ini.")
                    }
                }
            }
        }

        Text(
            text = "Modul",
            modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
        )
        if (modules.isEmpty()) {
            Text(
                text = "Belum ada modul terpasang.",
                modifier = Modifier.padding(horizontal = 16.dp),
            )
        } else {
            LazyColumn(
                modifier = Modifier.fillMaxWidth(),
                verticalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                items(modules) { id ->
                    Card(modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp)) {
                        Text(text = id, modifier = Modifier.padding(12.dp))
                    }
                }
            }
        }
    }
}
