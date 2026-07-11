<script setup lang="ts">
import { ref } from 'vue'
import { useRouter, useRoute } from 'vue-router'
import { LayoutDashboard, PieChart, HardDrive } from 'lucide-vue-next'

const router = useRouter()
const route = useRoute()

const menuItems = [
  { name: 'Dashboard', path: '/', icon: LayoutDashboard, label: '常规清理' },
  { name: 'Analyzer', path: '/analyzer', icon: PieChart, label: '磁盘分析' },
  { name: 'Scanner', path: '/scanner', icon: HardDrive, label: '大文件扫描' },
]

const navigateTo = (path: string) => {
  router.push(path)
}
</script>

<template>
  <div class="w-64 h-full bg-white/40 backdrop-blur-md border-r border-white/50 flex flex-col pt-8 pb-4">
    <div class="px-6 mb-8 flex items-center space-x-3">
      <div class="w-8 h-8 rounded-lg bg-primary flex items-center justify-center shadow-md">
        <span class="text-white font-bold text-xl">A</span>
      </div>
      <h1 class="text-xl font-bold text-gray-800 tracking-tight">AI Clean Master</h1>
    </div>
    
    <nav class="flex-1 px-4 space-y-2">
      <button
        v-for="item in menuItems"
        :key="item.path"
        @click="navigateTo(item.path)"
        :class="[
          'w-full flex items-center space-x-3 px-4 py-3 rounded-xl transition-all duration-200',
          route.path === item.path 
            ? 'bg-primary/10 text-primary shadow-sm' 
            : 'text-gray-600 hover:bg-white/50 hover:text-gray-900'
        ]"
      >
        <component :is="item.icon" class="w-5 h-5" :class="route.path === item.path ? 'text-primary' : 'text-gray-500'" />
        <span class="font-medium">{{ item.label }}</span>
      </button>
    </nav>
    
    <div class="px-6">
      <div class="text-xs text-gray-400 text-center">Powered by Tauri & AI</div>
    </div>
  </div>
</template>
