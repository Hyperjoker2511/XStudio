package com.xstudio.app.data

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

data class LogLine(
    val timestamp: String,
    val level: String,
    val tag: String,
    val message: String,
)

object AppLogger {
    private const val MAX_LINES = 250
    private val fmt = SimpleDateFormat("HH:mm:ss", Locale.US)
    private val _logs = MutableStateFlow<List<LogLine>>(emptyList())
    val logs: StateFlow<List<LogLine>> = _logs.asStateFlow()

    fun info(tag: String, msg: String) = append("INFO", tag, msg)
    fun warn(tag: String, msg: String) = append("WARN", tag, msg)
    fun error(tag: String, msg: String) = append("ERR", tag, msg)

    fun clear() {
        _logs.value = emptyList()
    }

    private fun append(level: String, tag: String, msg: String) {
        val safeMsg = msg.replace(Regex("gh[pousr]_[A-Za-z0-9_]{12,}"), "[REDACTED_TOKEN]")
        val line = LogLine(fmt.format(Date()), level, tag, safeMsg)
        _logs.value = (listOf(line) + _logs.value).take(MAX_LINES)
    }

    fun exportText(): String = _logs.value
        .reversed()
        .joinToString("\n") { "[${it.timestamp}] [${it.level}] ${it.tag}: ${it.message}" }
}
