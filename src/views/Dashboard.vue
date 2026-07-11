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
  HardDrive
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

// 状态定义：'idle' | 'scanning' | 'scanned' | 'cleaning' | 'done'
const status = ref<'idle' | 'scanning' | 'scanned' | 'cleaning' | 'done'>('idle')
const allFiles = ref<FileInfo[]>([])
const totalSize = ref(0)
const cleanedSize = ref(0)
const currentScanningFile = ref('')
const expandedCategories = ref<Record<string, boolean>>({
  UserTemp: false,
  SystemTemp: false,
  LogFiles: false
})

// 分类配置
const categories = [
  { id: 'UserTemp', name: '用户临时缓存', desc: '软件运行过程中产生的本地临时缓存文件，可以安全清理。' },
  { id: 'SystemTemp', name: '系统垃圾文件', desc: '系统或后台服务产生的临时工作文件，释放后不影响系统运行。' },
  { id: 'LogFiles', name: '系统日志文件', desc: '软件及系统记录的日志和报错信息，主要用于排故，日常无用。' }
]

// 各分类下的文件
const filesByCategory = computed(() => {
  const map: Record<string, FileInfo[]> = { UserTemp: [], SystemTemp: [], LogFiles: [] }
  allFiles.value.forEach(file => {
    if (map[file.category]) {
      map[file.category].push(file)
    } else {
      map.UserTemp.push(file) // 兜底
    }
  })
  return map
})

// 各分类的总大小
const sizeByCategory = computed(() => {
  const map: Record<string, number> = { UserTemp: 0, SystemTemp: 0, LogFiles: 0 }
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
  const map: Record<string, number> = { UserTemp: 0, SystemTemp: 0, LogFiles: 0 }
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
    status.value = 'done'
  } catch (err) {
    console.error(err)
    status.value = 'scanned'
    alert('清理过程中出错: ' + err)
  }
}

// 重置回首页
const reset = () => {
  status.value = 'idle'
  allFiles.value = []
  totalSize.value = 0
  selectedPaths.value.clear()
}

// 展开/收起分类
const toggleCategoryExpand = (catId: string) => {
  expandedCategories.value[catId] = !expandedCategories.value[catId]
}
</script>

<template>
  <div class="h-full flex flex-col space-y-6">
    <header class="flex justify-between items-center">
      <div>
        <h2 class="text-2xl font-bold text-gray-800">常规清理</h2>
        <p class="text-gray-500 mt-1">快速扫描系统临时文件和缓存，安全释放磁盘空间</p>
      </div>
    </header>
    
    <!-- 1. 初始状态 (Idle) -->
    <div v-if="status === 'idle'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-32 h-32 rounded-full bg-blue-50/80 border border-blue-100 flex items-center justify-center mb-6 shadow-md relative animate-pulse">
        <ShieldCheck class="w-16 h-16 text-primary" />
        <div class="absolute -inset-1 rounded-full border border-primary/20 animate-ping"></div>
      </div>
      <h3 class="text-2xl font-semibold text-gray-700 mb-2">准备好清理系统了吗？</h3>
      <p class="text-gray-500 mb-8 max-w-md">智能分析系统日志、临时文件及缓存数据，给电脑做个清爽的深层护理。</p>
      
      <button 
        @click="startScan"
        class="bg-primary hover:bg-primary-hover text-white font-medium py-3.5 px-10 rounded-full shadow-lg hover:shadow-xl transition-all duration-300 transform hover:-translate-y-0.5 flex items-center space-x-2"
      >
        <span>一键极速扫描</span>
      </button>
    </div>

    <!-- 2. 扫描中状态 (Scanning) -->
    <div v-else-if="status === 'scanning'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-32 h-32 rounded-full border-4 border-primary/20 border-t-primary flex items-center justify-center mb-8 animate-spin">
        <RefreshCw class="w-10 h-10 text-primary animate-reverse-spin" />
      </div>
      <h3 class="text-2xl font-semibold text-gray-700 mb-2">正在智能检索垃圾文件...</h3>
      <p class="text-gray-500 mb-4 max-w-md">扫描缓存、日志及临时冗余，请耐心等待。</p>
      <div class="w-full max-w-md bg-gray-200/50 rounded-full h-1.5 overflow-hidden">
        <div class="bg-primary h-full rounded-full animate-[progress_2s_infinite_linear] w-[60%]"></div>
      </div>
    </div>

    <!-- 3. 扫描完毕状态 (Scanned) -->
    <div v-else-if="status === 'scanned'" class="flex-1 flex flex-col space-y-6 overflow-hidden">
      <!-- 统计顶部面板 (仿电脑管家风格) -->
      <div class="fluent-panel p-6 flex justify-between items-center bg-gradient-to-r from-blue-50 to-white dark:from-gray-800 dark:to-gray-900 border-l-4 border-l-primary shadow-sm">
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
            class="bg-gray-100 hover:bg-gray-200 text-gray-700 px-5 py-3 rounded-xl text-sm font-medium transition-colors flex items-center space-x-2 border border-gray-200/50"
          >
            <ArrowLeft class="w-4 h-4" />
            <span>重新扫描</span>
          </button>
          <button 
            @click="startClean"
            :disabled="selectedPaths.size === 0"
            :class="[
              'px-8 py-3 rounded-xl text-base font-semibold transition-all shadow-md flex items-center space-x-2',
              selectedPaths.size > 0 
                ? 'bg-primary hover:bg-primary-hover text-white shadow-primary/30' 
                : 'bg-gray-200 text-gray-400 cursor-not-allowed shadow-none'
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
          class="fluent-panel border border-white/50 overflow-hidden"
        >
          <!-- 分类头部 -->
          <div class="p-4 flex items-center justify-between hover:bg-white/30 transition-colors">
            <div class="flex items-center space-x-3">
              <input 
                type="checkbox" 
                :checked="isCategoryAllSelected(cat.id)"
                :indeterminate="isCategoryIndeterminate(cat.id)"
                @change="toggleCategorySelect(cat.id)"
                class="w-4.5 h-4.5 text-primary border-gray-300 rounded focus:ring-primary/20 accent-primary"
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
                  <h4 class="font-semibold text-gray-800 text-sm flex items-center space-x-2">
                    <span>{{ cat.name }}</span>
                    <span class="text-xs font-normal text-gray-400">({{ filesByCategory[cat.id].length }} 个项)</span>
                  </h4>
                  <p class="text-xs text-gray-400 mt-0.5">{{ cat.desc }}</p>
                </div>
              </button>
            </div>
            <div class="text-right flex items-center space-x-4">
              <span class="text-sm font-semibold text-gray-600">
                <span class="text-primary">{{ formatBytes(selectedSizeByCategory[cat.id]) }}</span> / {{ formatBytes(sizeByCategory[cat.id]) }}
              </span>
            </div>
          </div>

          <!-- 展开文件明细 -->
          <div 
            v-if="expandedCategories[cat.id] && filesByCategory[cat.id].length > 0" 
            class="bg-gray-50/40 border-t border-gray-100 divide-y divide-gray-100 max-h-60 overflow-y-auto"
          >
            <div 
              v-for="file in filesByCategory[cat.id]" 
              :key="file.path" 
              class="px-8 py-2.5 flex items-center justify-between hover:bg-white/60 transition-colors text-xs text-gray-600"
            >
              <div class="flex items-center space-x-2.5 min-w-0 flex-1 mr-4">
                <input 
                  type="checkbox" 
                  :checked="selectedPaths.has(file.path)"
                  @change="toggleFileSelect(file.path)"
                  class="w-3.5 h-3.5 text-primary border-gray-300 rounded focus:ring-primary/20 accent-primary"
                />
                <FileText class="w-3.5 h-3.5 text-gray-400 flex-shrink-0" />
                <span class="truncate font-medium text-gray-700" :title="file.name">{{ file.name }}</span>
                <span class="truncate text-gray-400 text-[10px]" :title="file.path">{{ file.path }}</span>
              </div>
              <div class="flex-shrink-0 text-gray-500 font-medium">
                {{ formatBytes(file.size) }}
              </div>
            </div>
          </div>
          <div 
            v-else-if="expandedCategories[cat.id] && filesByCategory[cat.id].length === 0"
            class="bg-gray-50/40 border-t border-gray-100 py-4 text-center text-xs text-gray-400"
          >
            无该类别文件，状态良好。
          </div>
        </div>
      </div>
    </div>

    <!-- 4. 清理中状态 (Cleaning) -->
    <div v-else-if="status === 'cleaning'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-32 h-32 rounded-full border-4 border-red-200 border-t-red-500 flex items-center justify-center mb-8 animate-spin">
        <RefreshCw class="w-10 h-10 text-red-500 animate-reverse-spin" />
      </div>
      <h3 class="text-2xl font-semibold text-gray-700 mb-2">正在安全擦除冗余文件...</h3>
      <p class="text-gray-500 mb-4 max-w-md">执行深度擦除，正在释放磁盘空间。</p>
      <div class="w-full max-w-md bg-gray-200/50 rounded-full h-1.5 overflow-hidden">
        <div class="bg-red-500 h-full rounded-full animate-[progress_1.5s_infinite_linear] w-[75%]"></div>
      </div>
    </div>

    <!-- 5. 清理完成状态 (Done) -->
    <div v-else-if="status === 'done'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-32 h-32 rounded-full bg-green-50 border border-green-200 flex items-center justify-center mb-6 shadow-md relative animate-bounce">
        <CheckCircle class="w-16 h-16 text-green-500" />
      </div>
      <h3 class="text-2xl font-semibold text-gray-700 mb-2">清理完成！</h3>
      <p class="text-gray-500 mb-2 max-w-md">您的系统现在清爽了许多。</p>
      <div class="text-3xl font-extrabold text-green-600 mb-8">
        共释放空间: {{ formatBytes(cleanedSize) }}
      </div>
      
      <button 
        @click="reset"
        class="bg-primary hover:bg-primary-hover text-white font-medium py-3 px-8 rounded-full shadow-lg hover:shadow-xl transition-all duration-300 flex items-center space-x-2"
      >
        <span>返回首页</span>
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
