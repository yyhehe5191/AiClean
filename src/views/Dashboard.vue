<script setup lang="ts">
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { 
  ShieldCheck, 
  RefreshCw, 
  Trash2, 
  ChevronDown, 
  ChevronRight, 
  FileText, 
  CheckCircle, 
  Info, 
  ArrowLeft,
  HardDrive,
  Sparkles
} from 'lucide-vue-next'

interface FileInfo {
  name: string;
  path: string;
  size: number;
  is_dir: boolean;
  extension: string;
  category: string;
}

interface ScanResult {
  files: FileInfo[];
  total_size: number;
}

// 状态定义：'idle' | 'scanning' | 'scanned' | 'cleaning' | 'cleaned'
const status = ref<'idle' | 'scanning' | 'scanned' | 'cleaning' | 'cleaned'>('idle')
const allFiles = ref<FileInfo[]>([])
const totalSize = ref(0)
const cleanedSize = ref(0)
const currentScanningFile = ref('')
const expandedCategories = ref<Record<string, boolean>>({
  UserTemp: false,
  SystemTemp: false,
  LogFiles: false,
  EmptyDir: false
})

const displayLimits = ref<Record<string, number>>({
  UserTemp: 100,
  SystemTemp: 100,
  LogFiles: 100,
  EmptyDir: 100
})

const loadMore = (catId: string) => {
  displayLimits.value[catId] += 200
}

// 分类配置
const categories = [
  { id: 'UserTemp', name: '用户临时缓存', desc: '软件运行过程中产生的本地临时缓存文件，可以安全清理。' },
  { id: 'SystemTemp', name: '系统垃圾文件', desc: '系统或后台服务产生的临时工作文件，释放后不影响系统运行。' },
  { id: 'LogFiles', name: '系统日志文件', desc: '软件及系统记录的日志和报错信息，主要用于排故，日常无用。' },
  { id: 'EmptyDir', name: '空目录', desc: '各扫描路径下检测到的空文件夹，清理后不影响任何功能。' }
]

// 各分类下的文件
const filesByCategory = computed(() => {
  const map: Record<string, FileInfo[]> = { UserTemp: [], SystemTemp: [], LogFiles: [], EmptyDir: [] }
  allFiles.value.forEach(file => {
    if (map[file.category] !== undefined) {
      map[file.category].push(file)
    } else {
      map.UserTemp.push(file) // 兜底
    }
  })
  return map
})

// 各分类的总大小
const sizeByCategory = computed(() => {
  const map: Record<string, number> = { UserTemp: 0, SystemTemp: 0, LogFiles: 0, EmptyDir: 0 }
  allFiles.value.forEach(file => {
    if (map[file.category] !== undefined) {
      map[file.category] += file.size
    } else {
      map.UserTemp += file.size
    }
  })
  return map
})

// 选中的分类总大小
const selectedSizeByCategory = computed(() => {
  const map: Record<string, number> = { UserTemp: 0, SystemTemp: 0, LogFiles: 0, EmptyDir: 0 }
  allFiles.value.forEach(file => {
    if (selectedPaths.value.has(file.path)) {
      if (map[file.category] !== undefined) {
        map[file.category] += file.size
      } else {
        map.UserTemp += file.size
      }
    }
  })
  return map
})

// 选择管理
const selectedPaths = ref<Set<string>>(new Set())

// 判断分类是否全选
const isCategoryAllSelected = (catId: string) => {
  const catFiles = filesByCategory.value[catId]
  if (catFiles.length === 0) return false
  return catFiles.every(f => selectedPaths.value.has(f.path))
}

// 判断分类是否半选
const isCategoryIndeterminate = (catId: string) => {
  const catFiles = filesByCategory.value[catId]
  if (catFiles.length === 0) return false
  const selectedCount = catFiles.filter(f => selectedPaths.value.has(f.path)).length
  return selectedCount > 0 && selectedCount < catFiles.length
}

// 切换分类选择
const toggleCategorySelect = (catId: string) => {
  const catFiles = filesByCategory.value[catId]
  if (isCategoryAllSelected(catId)) {
    // 取消全选
    catFiles.forEach(f => selectedPaths.value.delete(f.path))
  } else {
    // 全选
    catFiles.forEach(f => selectedPaths.value.add(f.path))
  }
}

// 切换单文件选择
const toggleFileSelect = (path: string) => {
  if (selectedPaths.value.has(path)) {
    selectedPaths.value.delete(path)
  } else {
    selectedPaths.value.add(path)
  }
}

// 选中的总大小
const selectedTotalSize = computed(() => {
  return allFiles.value
    .filter(f => selectedPaths.value.has(f.path))
    .reduce((sum, f) => sum + f.size, 0)
})

// 字节格式化
const formatBytes = (bytes: number, decimals = 2) => {
  if (bytes === 0) return '0 Bytes'
  const k = 1024
  const dm = decimals < 0 ? 0 : decimals
  const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(dm)) + ' ' + sizes[i]
}

// 开始扫描
const startScan = async () => {
  status.value = 'scanning'
  currentScanningFile.value = '正在检索系统目录...'
  allFiles.value = []
  totalSize.value = 0
  selectedPaths.value.clear()

  try {
    // 模拟一下扫描滚动效果以增强视觉体验
    setTimeout(async () => {
      try {
        const result = await invoke<ScanResult>('scan_junk_files')
        allFiles.value = result.files
        totalSize.value = result.total_size
        
        // 默认全部选中
        result.files.forEach(f => selectedPaths.value.add(f.path))
        
        status.value = 'scanned'
      } catch (err) {
        console.error(err)
        status.value = 'idle'
        alert('扫描失败: ' + err)
      }
    }, 1200)
  } catch (err) {
    status.value = 'idle'
    alert('调用后端服务出错: ' + err)
  }
}

// 开始清理
const startClean = async () => {
  if (selectedPaths.value.size === 0) return
  status.value = 'cleaning'
  
  const pathsToClean = Array.from(selectedPaths.value)
  try {
    const size = await invoke<number>('clean_files', { paths: pathsToClean })
    cleanedSize.value = size
    status.value = 'cleaned'
  } catch (err) {
    console.error(err)
    status.value = 'scanned'
    alert('清理过程中出错: ' + err)
  }
}

// 返回已更新的扫描结果（不重新扫描，秒回）
const goBackToResults = () => {
  // 过滤掉已成功清理的路径
  allFiles.value = allFiles.value.filter(file => !selectedPaths.value.has(file.path))
  totalSize.value = allFiles.value.reduce((sum, file) => sum + file.size, 0)
  selectedPaths.value.clear()
  
  if (allFiles.value.length === 0) {
    status.value = 'idle'
  } else {
    status.value = 'scanned'
  }
}

// 重置回首页
const reset = () => {
  status.value = 'idle'
  allFiles.value = []
  totalSize.value = 0
  selectedPaths.value.clear()
  Object.keys(displayLimits.value).forEach(key => displayLimits.value[key] = 100)
}

// 展开/收起分类
const toggleCategoryExpand = (catId: string) => {
  expandedCategories.value[catId] = !expandedCategories.value[catId]
}

// 滚动到底部自动加载更多
const handleScroll = (event: Event, catId: string) => {
  const target = event.currentTarget as HTMLElement
  if (!target) return
  const threshold = 30 // 触发加载的距离阈值(像素)
  if (target.scrollHeight - target.scrollTop - target.clientHeight <= threshold) {
    if (filesByCategory.value[catId].length > displayLimits.value[catId]) {
      loadMore(catId)
    }
  }
}
</script>

<template>
  <div class="h-full flex flex-col space-y-6">
    <header class="flex justify-between items-center">
      <div>
        <h2 class="text-2xl font-bold text-gray-800 dark:text-gray-100 transition-colors duration-500">常规清理</h2>
        <p class="text-gray-500 dark:text-gray-400 mt-1 transition-colors duration-500">快速扫描系统临时文件和缓存，安全释放磁盘空间</p>
      </div>
    </header>
    
    <!-- 1. 初始状态 (Idle) -->
    <div v-if="status === 'idle'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-32 h-32 rounded-full bg-blue-50/80 dark:bg-blue-900/30 border border-blue-100 dark:border-blue-800 flex items-center justify-center mb-6 shadow-md relative animate-pulse">
        <ShieldCheck class="w-16 h-16 text-primary dark:text-blue-400" />
        <div class="absolute -inset-1 rounded-full border border-primary/20 dark:border-blue-400/20 animate-ping"></div>
      </div>
      <h3 class="text-2xl font-semibold text-gray-700 dark:text-gray-200 mb-2 transition-colors duration-500">准备好清理系统了吗？</h3>
      <p class="text-gray-500 dark:text-gray-400 mb-8 max-w-md transition-colors duration-500">智能分析系统日志、临时文件及缓存数据，给电脑做个清爽的深层护理。</p>
      
      <button 
        @click="startScan"
        class="bg-gradient-to-r from-blue-600 to-indigo-600 hover:from-blue-500 hover:to-indigo-500 text-white font-semibold py-3.5 px-10 rounded-full shadow-lg shadow-blue-500/30 hover:shadow-xl hover:shadow-blue-500/40 transition-all duration-300 transform hover:scale-105 active:scale-95 flex items-center space-x-2"
      >
        <span>一键极速扫描</span>
      </button>
    </div>

    <!-- 2. 扫描中状态 (Scanning) -->
    <div v-else-if="status === 'scanning'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-32 h-32 rounded-full border-4 border-primary/20 dark:border-blue-500/20 border-t-primary dark:border-t-blue-400 flex items-center justify-center mb-8 animate-spin">
        <RefreshCw class="w-10 h-10 text-primary dark:text-blue-400 animate-reverse-spin" />
      </div>
      <h3 class="text-2xl font-semibold text-gray-700 dark:text-gray-200 mb-2 transition-colors duration-500">正在智能检索垃圾文件...</h3>
      <p class="text-gray-500 dark:text-gray-400 mb-4 max-w-md transition-colors duration-500">扫描缓存、日志及临时冗余，请耐心等待。</p>
      <div class="w-full max-w-md bg-gray-200/50 dark:bg-slate-700/50 rounded-full h-1.5 overflow-hidden">
        <div class="bg-primary dark:bg-blue-500 h-full rounded-full animate-[progress_2s_infinite_linear] w-[60%]"></div>
      </div>
    </div>

    <!-- 3. 扫描完毕状态 (Scanned) -->
    <div v-else-if="status === 'scanned'" class="flex-1 flex flex-col space-y-6 overflow-hidden">
      <!-- 统计顶部面板 (仿电脑管家风格) -->
      <div class="fluent-panel p-6 flex justify-between items-center bg-gradient-to-r from-blue-50 to-white dark:from-slate-800 dark:to-slate-800/80 border-l-4 border-l-primary shadow-sm">
        <div class="flex items-center space-x-5">
          <div class="w-16 h-16 bg-blue-100 dark:bg-blue-900/30 rounded-2xl flex items-center justify-center text-primary shadow-inner">
            <HardDrive class="w-8 h-8" />
          </div>
          <div>
            <h3 class="text-2xl font-bold text-gray-800 dark:text-gray-100">
              共发现{{ formatBytes(totalSize) }}可清理项
            </h3>
            <p class="text-sm text-primary font-medium mt-1">
              清理所选项可释放 {{ formatBytes(selectedTotalSize) }}
            </p>
          </div>
        </div>
        <div class="flex items-center space-x-3">
          <button 
            @click="reset"
            class="bg-gray-100 hover:bg-gray-200 dark:bg-slate-700 dark:hover:bg-slate-600 text-gray-700 dark:text-gray-200 px-5 py-3 rounded-xl text-sm font-medium transition-colors flex items-center space-x-2 border border-gray-200/50 dark:border-slate-600/50"
          >
            <ArrowLeft class="w-4 h-4" />
            <span>重新扫描</span>
          </button>
          <button 
            @click="startClean"
            :disabled="selectedPaths.size === 0"
            :class="[
              'px-8 py-3 rounded-xl text-base font-semibold transition-all duration-300 flex items-center space-x-2 transform active:scale-95',
              selectedPaths.size > 0 
                ? 'bg-gradient-to-r from-blue-600 to-indigo-600 hover:from-blue-500 hover:to-indigo-500 text-white shadow-lg shadow-blue-500/30 hover:shadow-xl hover:shadow-blue-500/40 hover:-translate-y-0.5' 
                : 'bg-gray-200 dark:bg-slate-700 text-gray-400 dark:text-slate-500 cursor-not-allowed shadow-none'
            ]"
          >
            <span>立即清理</span>
          </button>
        </div>
      </div>

      <!-- 分类列表 -->
      <div class="flex-1 overflow-y-auto space-y-4 pr-1">
        <div 
          v-for="cat in categories" 
          :key="cat.id" 
          class="fluent-panel border border-white/50 dark:border-slate-700/50 overflow-hidden"
        >
          <!-- 分类头部 -->
          <div class="p-4 flex items-center justify-between hover:bg-white/30 dark:hover:bg-slate-700/30 transition-colors">
            <div class="flex items-center space-x-3">
              <input 
                type="checkbox" 
                :checked="isCategoryAllSelected(cat.id)"
                :indeterminate="isCategoryIndeterminate(cat.id)"
                @change="toggleCategorySelect(cat.id)"
                class="custom-checkbox w-[18px] h-[18px]"
              />
              <button 
                @click="toggleCategoryExpand(cat.id)" 
                class="flex items-center text-left"
              >
                <component 
                  :is="expandedCategories[cat.id] ? ChevronDown : ChevronRight" 
                  class="w-4 h-4 text-gray-400 mr-2" 
                />
                <div>
                  <h4 class="font-semibold text-gray-800 dark:text-gray-200 text-sm flex items-center space-x-2">
                    <span>{{ cat.name }}</span>
                    <span class="text-xs font-normal text-gray-400 dark:text-slate-500">({{ filesByCategory[cat.id].length }} 个项)</span>
                  </h4>
                  <p class="text-xs text-gray-400 mt-0.5">{{ cat.desc }}</p>
                </div>
              </button>
            </div>
            <div class="text-right flex items-center space-x-4">
              <span class="text-sm font-semibold text-gray-600 dark:text-gray-300">
                <span class="text-primary dark:text-blue-400">{{ formatBytes(selectedSizeByCategory[cat.id]) }}</span> / {{ formatBytes(sizeByCategory[cat.id]) }}
              </span>
            </div>
          </div>

          <!-- 展开文件明细 -->
          <div 
            v-if="expandedCategories[cat.id] && filesByCategory[cat.id].length > 0" 
            class="bg-gray-50/40 dark:bg-slate-800/80 border-t border-gray-100 dark:border-slate-700/50 divide-y divide-gray-100 dark:divide-slate-700/50 max-h-60 overflow-y-auto"
            @scroll="handleScroll($event, cat.id)"
          >
            <div 
              v-for="file in filesByCategory[cat.id].slice(0, displayLimits[cat.id])" 
              :key="file.path" 
              class="px-8 py-2.5 flex items-center justify-between hover:bg-white/60 dark:hover:bg-slate-700/50 transition-colors text-xs text-gray-600 dark:text-gray-300"
            >
              <div class="flex items-center space-x-2.5 min-w-0 flex-1 mr-4">
                <input 
                  type="checkbox" 
                  :checked="selectedPaths.has(file.path)"
                  @change="toggleFileSelect(file.path)"
                  class="custom-checkbox custom-checkbox-sm w-3.5 h-3.5"
                />
                <FileText class="w-3.5 h-3.5 text-gray-400 flex-shrink-0" />
                <span class="truncate font-medium text-gray-700 dark:text-gray-200" :title="file.name">{{ file.name }}</span>
                <span class="truncate text-gray-400 dark:text-slate-500 text-[10px]" :title="file.path">{{ file.path }}</span>
              </div>
              <div class="flex-shrink-0 text-gray-500 dark:text-gray-400 font-medium">
                {{ formatBytes(file.size) }}
              </div>
            </div>
            
            <!-- 自动加载更多提示 -->
            <div 
              v-if="filesByCategory[cat.id].length > displayLimits[cat.id]" 
              class="py-3 flex justify-center items-center space-x-2 text-xs text-gray-400 dark:text-slate-500 font-medium bg-gray-50/50 dark:bg-slate-800/50 border-t border-gray-100/50 dark:border-slate-700/30"
            >
              <RefreshCw class="w-3 h-3 animate-spin text-gray-400 dark:text-slate-500" />
              <span>自动加载中 (剩余 {{ filesByCategory[cat.id].length - displayLimits[cat.id] }} 项)</span>
            </div>
          </div>
          <div 
            v-else-if="expandedCategories[cat.id] && filesByCategory[cat.id].length === 0"
            class="bg-gray-50/40 dark:bg-slate-800/80 border-t border-gray-100 dark:border-slate-700/50 py-4 text-center text-xs text-gray-400 dark:text-slate-500"
          >
            无该类别文件，状态良好。
          </div>
        </div>
      </div>
    </div>

    <!-- 4. 清理中状态 (Cleaning) -->
    <div v-else-if="status === 'cleaning'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-32 h-32 rounded-full border-4 border-red-200 dark:border-red-500/30 border-t-red-500 dark:border-t-red-400 flex items-center justify-center mb-8 animate-spin">
        <RefreshCw class="w-10 h-10 text-red-500 dark:text-red-400 animate-reverse-spin" />
      </div>
      <h3 class="text-2xl font-semibold text-gray-700 dark:text-gray-200 mb-2">正在安全擦除冗余文件...</h3>
      <p class="text-gray-500 dark:text-gray-400 mb-4 max-w-md">请不要关闭应用程序或电脑电源。</p>
      <div class="w-full max-w-md bg-gray-200/50 dark:bg-slate-700/50 rounded-full h-1.5 overflow-hidden">
        <div class="bg-red-500 h-full rounded-full animate-[progress_1s_infinite_linear] w-[80%]"></div>
      </div>
    </div>

    <!-- 5. 清理完成状态 (Cleaned) -->
    <div v-else-if="status === 'cleaned'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-32 h-32 rounded-full bg-green-50/80 dark:bg-green-900/30 border border-green-100 dark:border-green-800 flex items-center justify-center mb-6 shadow-md relative">
        <Sparkles class="w-16 h-16 text-green-500 dark:text-green-400" />
      </div>
      <h3 class="text-3xl font-bold text-gray-800 dark:text-gray-100 mb-3">清理完成！</h3>
      <p class="text-gray-500 dark:text-gray-400 mb-1 max-w-md text-lg">成功释放了 <span class="text-green-600 dark:text-green-400 font-bold">{{ formatBytes(cleanedSize) }}</span> 的磁盘空间</p>
      <p class="text-gray-400 dark:text-slate-500 mb-8 max-w-md text-sm">你的电脑现在如火箭般轻盈 🚀</p>
      
      <button 
        @click="goBackToResults"
        class="bg-primary hover:bg-primary-hover text-white font-medium py-3 px-8 rounded-full shadow-lg hover:shadow-xl transition-all duration-300 flex items-center space-x-2"
      >
        <span>返回</span>
      </button>
    </div>
  </div>
</template>

<style>
@keyframes progress {
  0% { transform: translateX(-100%); }
  100% { transform: translateX(200%); }
}

.animate-reverse-spin {
  animation: reverse-spin 1.5s linear infinite;
}

@keyframes reverse-spin {
  from { transform: rotate(360deg); }
  to { transform: rotate(0deg); }
}
</style>
