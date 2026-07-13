<script setup lang="ts">
import { ref } from 'vue'
import { useRouter, useRoute } from 'vue-router'
import { LayoutDashboard, PieChart, HardDrive, Sparkles, Sun, Moon, Settings } from 'lucide-vue-next'
import { isDark, toggleDark } from '../composables/useTheme'

const router = useRouter()
const route = useRoute()

const menuItems = [
  { 
    name: 'Dashboard', 
    path: '/', 
    icon: LayoutDashboard, 
    label: '常规清理',
    activeBg: 'from-blue-500/10 to-transparent',
    activeBar: 'bg-blue-500',
    activeIcon: 'text-blue-500',
    activeText: 'text-blue-600 dark:text-blue-400 font-bold'
  },
  { 
    name: 'Analyzer', 
    path: '/analyzer', 
    icon: PieChart, 
    label: '磁盘分析',
    activeBg: 'from-purple-500/10 to-transparent',
    activeBar: 'bg-purple-500',
    activeIcon: 'text-purple-500',
    activeText: 'text-purple-600 dark:text-purple-400 font-bold'
  },
  { 
    name: 'Scanner', 
    path: '/scanner', 
    icon: HardDrive, 
    label: '大文件扫描',
    activeBg: 'from-emerald-500/10 to-transparent',
    activeBar: 'bg-emerald-500',
    activeIcon: 'text-emerald-500',
    activeText: 'text-emerald-600 dark:text-emerald-400 font-bold'
  },
  { 
    name: 'Settings', 
    path: '/settings', 
    icon: Settings, 
    label: '系统设置',
    activeBg: 'from-amber-500/10 to-transparent',
    activeBar: 'bg-amber-500',
    activeIcon: 'text-amber-500',
    activeText: 'text-amber-600 dark:text-amber-400 font-bold'
  },
]

const navigateTo = (path: string) => {
  router.push(path)
}
</script>


<template>
  <div class="w-64 h-full bg-white/40 dark:bg-slate-900/60 backdrop-blur-md border-r border-white/50 dark:border-slate-700/50 flex flex-col pt-8 pb-6 transition-colors duration-500">
    <div class="px-6 mb-10 flex items-center space-x-3 mt-4">
      <div class="w-10 h-10 rounded-xl bg-gradient-to-br from-blue-500 to-indigo-600 flex items-center justify-center shadow-lg shadow-blue-500/30">
        <Sparkles class="text-white w-5 h-5" />
      </div>
      <h1 class="text-[1.35rem] font-extrabold bg-clip-text text-transparent bg-gradient-to-r from-gray-800 to-gray-500 dark:from-gray-100 dark:to-gray-400 tracking-tight transition-colors duration-500">Any Clean</h1>
    </div>
    
    <nav class="flex-1 px-4 space-y-2">
      <button
        v-for="item in menuItems"
        :key="item.path"
        @click="navigateTo(item.path)"
        class="w-full relative group px-4 py-3.5 rounded-xl transition-all duration-300 flex items-center space-x-3 hover:translate-x-1"
        :class="route.path === item.path ? `bg-gradient-to-r ${item.activeBg}` : 'hover:bg-white/60 dark:hover:bg-slate-700/50'"
      >
        <div v-if="route.path === item.path" class="absolute left-0 top-1/2 -translate-y-1/2 w-1 h-6 rounded-r-md" :class="item.activeBar"></div>
        
        <component :is="item.icon" class="w-5 h-5 transition-colors" :class="route.path === item.path ? item.activeIcon : 'text-gray-400 dark:text-slate-500 group-hover:text-gray-600 dark:group-hover:text-gray-300'" />
        <span class="font-medium tracking-wide text-sm" :class="route.path === item.path ? item.activeText : 'text-gray-600 dark:text-gray-400 group-hover:text-gray-900 dark:group-hover:text-gray-100'">{{ item.label }}</span>
      </button>
    </nav>
    
    <div class="px-6 space-y-4">
      <!-- Dark Mode Toggle -->
      <div class="bg-gray-100/80 dark:bg-slate-800/80 rounded-2xl p-1 flex items-center cursor-pointer transition-colors duration-500 shadow-inner" @click="toggleDark">
        <div class="flex-1 flex justify-center items-center py-2 rounded-xl transition-all duration-300 relative z-10"
             :class="!isDark ? 'bg-white shadow-sm text-amber-500' : 'text-gray-500 dark:text-gray-400 hover:text-gray-300'">
          <Sun class="w-4 h-4 mr-2" />
          <span class="text-xs font-semibold">浅色模式</span>
        </div>
        <div class="flex-1 flex justify-center items-center py-2 rounded-xl transition-all duration-300 relative z-10"
             :class="isDark ? 'bg-slate-700 shadow-sm text-blue-400' : 'text-gray-500 hover:text-gray-700'">
          <Moon class="w-4 h-4 mr-2" />
          <span class="text-xs font-semibold">深色模式</span>
        </div>
      </div>
      
      <div class="text-[10px] text-gray-400 dark:text-slate-500 text-center font-medium">Powered by Yonghe</div>
    </div>
  </div>
</template>
