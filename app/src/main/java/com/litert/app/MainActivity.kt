package com.litert.app

import android.graphics.Color
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Bolt
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import com.litert.app.sam.SamDemoScreen
import com.litert.app.sam.SamViewModel
import com.litert.app.ui.theme.LiteRTAndroidTheme
import com.litert.app.verify.VerifyScreen
import com.litert.app.verify.VerifyViewModel

/**
 * 应用主入口：底部导航托管「LiteRT 验证」与「SAM 演示」两个页面。
 */
class MainActivity : ComponentActivity() {

    private val verifyViewModel: VerifyViewModel by viewModels()
    private val samViewModel: SamViewModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // 深空科技主题：系统栏使用透明背景与浅色图标。
        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
            navigationBarStyle = SystemBarStyle.dark(Color.TRANSPARENT),
        )
        setContent {
            LiteRTAndroidTheme {
                LiteRtApp(
                    verifyViewModel = verifyViewModel,
                    samViewModel = samViewModel,
                )
            }
        }
    }
}

/** 主界面骨架：底部导航 + 当前页内容；选中项经 rememberSaveable 在重建后保持。 */
@Composable
private fun LiteRtApp(
    verifyViewModel: VerifyViewModel,
    samViewModel: SamViewModel,
) {
    var selectedTab by rememberSaveable { mutableIntStateOf(0) }
    Scaffold(
        bottomBar = {
            NavigationBar {
                NavigationBarItem(
                    selected = selectedTab == 0,
                    onClick = { selectedTab = 0 },
                    icon = {
                        Icon(
                            imageVector = Icons.Filled.PlayArrow,
                            contentDescription = null,
                        )
                    },
                    label = { Text(stringResource(R.string.tab_verify)) },
                )
                NavigationBarItem(
                    selected = selectedTab == 1,
                    onClick = { selectedTab = 1 },
                    icon = {
                        Icon(
                            imageVector = Icons.Filled.Bolt,
                            contentDescription = null,
                        )
                    },
                    label = { Text(stringResource(R.string.tab_sam)) },
                )
            }
        },
    ) { padding ->
        when (selectedTab) {
            0 -> VerifyScreen(
                viewModel = verifyViewModel,
                modifier = Modifier.padding(padding),
            )
            else -> SamDemoScreen(
                viewModel = samViewModel,
                modifier = Modifier.padding(padding),
            )
        }
    }
}
