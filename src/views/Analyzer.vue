<script setup lang="ts">
import { ref, onMounted, onUnmounted, nextTick, computed, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import * as echarts from 'echarts'
import { isDark } from '../composables/useTheme'
import { 
  Sparkles, 
  FolderSearch, 
  Folder, 
  File, 
  Trash2, 
  RefreshCw, 
  FileQuestion,
  ExternalLink,
  ArrowLeft,
  FolderOpen,
  Bot,
  AlertTriangle,
  Loader2,
  PieChart,
  X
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

// 状态管理
const selectedDir = ref('')
const currentPath = ref('')
const pathHistory = ref<string[]>([])
const status = ref<'idle' | 'scanning' | 'scanned'>('idle')
const allItems = ref<FileInfo[]>([])
const totalSize = ref(0)
const selectedItem = ref<FileInfo | null>(null)
const aiAnalysisText = ref('')
const aiLoading = ref(false)
const isBatchAnalyzing = ref(false)
const aiAnalysisCache = ref<Record<string, string>>({})
const isAiPanelOpen = ref(true)

// ECharts 实例和容器
const chartRef = ref<HTMLDivElement | null>(null)
let chartInstance: echarts.ECharts | null = null

// 字节格式化
const formatBytes = (bytes: number, decimals = 2) => {
  if (bytes === 0) return '0 Bytes'
  const k = 1024
  const dm = decimals < 0 ? 0 : decimals
  const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(dm)) + ' ' + sizes[i]
}

// 载入特定文件夹内容 (子目录 O(1) 秒切)
const loadDirectory = async (path: string) => {
  selectedItem.value = null
  aiAnalysisText.value = ''
  
  try {
    const result = await invoke<ScanResult>('get_directory_size', { path })
    allItems.value = result.files
    totalSize.value = result.total_size
    status.value = 'scanned'
    
    // Fetch cached AI analysis from SQLite database
    try {
      const cached = await invoke<Record<string, string>>('get_batch_ai_analysis', {
        paths: result.files.map(f => f.path)
      })
      Object.assign(aiAnalysisCache.value, cached)
    } catch (dbErr) {
      console.error('Failed to load DB cache', dbErr)
    }
    
    // 初始化 ECharts
    nextTick(() => {
      initChart()
    })
  } catch (err) {
    console.error(err)
    status.value = 'idle'
    alert('读取文件夹失败: ' + err)
  }
}

// 首次选择并全局深度分析文件夹
const chooseDirectory = async () => {
  try {
    const dir = await invoke<string>('select_directory')
    if (dir) {
      await performAnalysis(dir)
    }
  } catch (err) {
    if (err !== 'Operation cancelled') {
      alert('选择文件夹失败: ' + err)
    }
  }
}

// 一键扫描默认目录
const quickScanDefault = async () => {
  try {
    const defaultDir = await invoke<string>('get_default_scan_dir')
    await performAnalysis(defaultDir)
  } catch (err) {
    console.error(err)
  }
}

const performAnalysis = async (dir: string) => {
  selectedDir.value = dir
  currentPath.value = dir
  pathHistory.value = []
  
  status.value = 'scanning'
  selectedItem.value = null
  aiAnalysisText.value = ''
  
  try {
    const result = await invoke<ScanResult>('analyze_disk_space_deep', { targetDir: dir })
    allItems.value = result.files
    totalSize.value = result.total_size
    status.value = 'scanned'
    
    try {
      const cached = await invoke<Record<string, string>>('get_batch_ai_analysis', {
        paths: result.files.map(f => f.path)
      })
      Object.assign(aiAnalysisCache.value, cached)
    } catch (dbErr) {
      console.error('Failed to load DB cache', dbErr)
    }
    
    nextTick(() => {
      initChart()
    })
  } catch (err) {
    console.error(err)
    status.value = 'idle'
    alert('读取文件夹失败: ' + err)
  }
}

// 批量执行 DeepSeek V4 Flash AI 分析
const batchAnalyze = async () => {
  if (allItems.value.length === 0) return
  isBatchAnalyzing.value = true
  aiAnalysisCache.value = {}
  selectedItem.value = null
  aiAnalysisText.value = ''
  
  try {
    const result = await invoke<Record<string, string>>('batch_analyze_with_deepseek', {
      files: allItems.value
    })
    Object.assign(aiAnalysisCache.value, result)
    
    // Save to SQLite
    try {
      await invoke('save_batch_ai_analysis', { results: result })
    } catch (saveErr) {
      console.error('Failed to save to SQLite', saveErr)
    }
  } catch (err) {
    console.error(err)
    alert('批量 AI 诊断失败: ' + err)
  } finally {
    isBatchAnalyzing.value = false
  }
}

// 下钻深度导航
const drillDown = (item: FileInfo) => {
  if (!item.is_dir) return
  pathHistory.value.push(currentPath.value)
  currentPath.value = item.path
  loadDirectory(item.path)
}

// 返回上一级 (pop history)
const goBack = () => {
  if (pathHistory.value.length === 0) return
  const prev = pathHistory.value.pop()
  if (prev) {
    currentPath.value = prev
    loadDirectory(prev)
  }
}

// 双击行下钻
const handleDblClick = (item: FileInfo) => {
  if (item.is_dir) {
    drillDown(item)
  }
}

// 当前路径的面包屑分段
const pathSegments = computed(() => {
  if (!currentPath.value) return []
  return currentPath.value.split(/[\\/]+/).filter(Boolean)
})

// 面包屑导航跳转
const navigateToSegment = (index: number) => {
  if (!currentPath.value) return
  const isWindows = currentPath.value.includes('\\') || currentPath.value.startsWith('D:') || currentPath.value.startsWith('C:')
  const separator = isWindows ? '\\' : '/'
  const parts = currentPath.value.split(/[\\/]+/).filter(Boolean)
  
  let targetParts = parts.slice(0, index + 1)
  let targetPath = targetParts.join(separator)
  
  if (isWindows && targetPath.endsWith(':')) {
    targetPath += '\\'
  } else if (!isWindows && !targetPath.startsWith('/')) {
    targetPath = '/' + targetPath
  }
  
  if (targetPath === currentPath.value) return
  
  pathHistory.value.push(currentPath.value)
  currentPath.value = targetPath
  loadDirectory(targetPath)
}

// 初始化 ECharts 饼图
const initChart = () => {
  if (!chartRef.value) return
  
  if (chartInstance) {
    chartInstance.dispose()
  }
  
  chartInstance = echarts.init(chartRef.value, isDark.value ? 'dark' : undefined)
  
  // 整理数据，展示前 5 个大项，其余的合并为“其他”
  const topItems = allItems.value.slice(0, 5)
  const otherSize = allItems.value.slice(5).reduce((sum, item) => sum + item.size, 0)
  
  const chartData = topItems.map(item => ({
    name: item.name,
    value: item.size
  }))
  
  if (otherSize > 0) {
    chartData.push({
      name: '其他小项合并',
      value: otherSize
    })
  }

  const option: echarts.EChartsOption = {
    tooltip: {
      trigger: 'item',
      formatter: (params: any) => {
        return `${params.marker} <b>${params.name}</b><br/>大小: ${formatBytes(params.value)} (${params.percent}%)`
      }
    },
    legend: {
      orient: 'vertical',
      right: '5%',
      top: 'center',
      textStyle: {
        color: '#4b5563',
        fontSize: 11
      },
      itemWidth: 12,
      itemHeight: 12
    },
    series: [
      {
        name: '空间占比',
        type: 'pie',
        radius: ['45%', '75%'],
        center: ['35%', '50%'],
        avoidLabelOverlap: false,
        itemStyle: {
          borderRadius: 8,
          borderColor: '#ffffff',
          borderWidth: 2
        },
        label: {
          show: false
        },
        emphasis: {
          label: {
            show: false
          }
        },
        labelLine: {
          show: false
        },
        data: chartData
      }
    ]
  }
  
  chartInstance.setOption(option)
}

// 监听主题变化，重绘图表
watch(isDark, () => {
  if (status.value === 'scanned') {
    initChart()
  }
})

// 选中项展示缓存的 AI 分析结果
const selectItem = (item: FileInfo) => {
  selectedItem.value = item
  if (aiAnalysisCache.value[item.path]) {
    aiAnalysisText.value = aiAnalysisCache.value[item.path]
  } else {
    aiAnalysisText.value = '暂无分析数据，请点击上方“✨ DeepSeek 批量分析”按钮获取当前目录下所有文件的深度诊断。'
  }
  isAiPanelOpen.value = true
}

const showDeleteModal = ref(false)
const itemToDelete = ref<FileInfo | null>(null)
const isDeleting = ref(false)

// 删除项
const deleteItem = (item: FileInfo) => {
  itemToDelete.value = item
  showDeleteModal.value = true
}

const confirmDelete = async () => {
  if (!itemToDelete.value) return
  
  isDeleting.value = true
  const item = itemToDelete.value
  
  try {
    if (item.is_dir) {
      await invoke('delete_directory', { path: item.path })
    } else {
      await invoke('delete_file', { path: item.path })
    }
    
    // 更新列表
    allItems.value = allItems.value.filter(i => i.path !== item.path)
    totalSize.value -= item.size
    
    // 如果删除的是当前选中的项，清空选中状态
    if (selectedItem.value?.path === item.path) {
      selectedItem.value = null
      aiAnalysisText.value = ''
    }
    
    // 重新生成图表
    initChart()
    showDeleteModal.value = false
  } catch (err) {
    alert('删除失败: ' + err)
  } finally {
    isDeleting.value = false
    itemToDelete.value = null
  }
}

// 在资源管理器中定位
const locateInExplorer = async (path: string) => {
  try {
    await invoke('reveal_in_explorer', { path })
  } catch (err) {
    alert('打开资源管理器失败: ' + err)
  }
}

// 处理窗口缩放
const handleResize = () => {
  if (chartInstance) {
    chartInstance.resize()
  }
}

onMounted(async () => {
  window.addEventListener('resize', handleResize)
  if (window.innerWidth < 1024) {
    isAiPanelOpen.value = false
  }
  try {
    selectedDir.value = await invoke<string>('get_default_scan_dir')
  } catch (e) {
    console.error('Failed to get default dir:', e)
  }
})

onUnmounted(() => {
  window.removeEventListener('resize', handleResize)
  if (chartInstance) {
    chartInstance.dispose()
  }
})

// 将 Markdown 形式的建议转换为简单的 HTML/渲染列表
const formattedReport = computed(() => {
  if (!aiAnalysisText.value) return []
  
  const lines = aiAnalysisText.value.split('\n')
  return lines.map(line => {
    if (line.startsWith('### ')) {
      return { type: 'h3', text: line.replace('### ', '') }
    } else if (line.startsWith('- **')) {
      const parts = line.replace('- **', '').split('**: ')
      return { type: 'kv', key: parts[0] || '', val: (parts[1] || '').replace(/`/g, '') }
    } else if (line.startsWith('#### ')) {
      return { type: 'h4', text: line.replace('#### ', '') }
    } else if (line.startsWith('🟢') || line.startsWith('🟡') || line.startsWith('⚠️')) {
      return { type: 'alert', text: line }
    } else {
      return { type: 'p', text: line.replace(/\*\*/g, '') }
    }
  })
})
</script>

<template>
  <div class="h-full flex flex-col space-y-6 overflow-hidden">
    <header class="flex justify-between items-center flex-shrink-0">
      <div>
        <h2 class="text-2xl font-bold text-gray-800 dark:text-gray-100 transition-colors duration-500">磁盘空间分析</h2>
        <p class="text-gray-500 dark:text-gray-400 mt-1 transition-colors duration-500">深度扫描文件夹大小占比，图表化直观呈现空间占用情况</p>
      </div>
      <div class="flex items-center space-x-3">
        <!-- AI 诊断面板开关 -->
        <button 
          v-if="status === 'scanned'"
          @click="isAiPanelOpen = !isAiPanelOpen"
          :class="[
            'px-4 py-2.5 border rounded-xl text-sm font-semibold transition-all duration-300 flex items-center space-x-2 shadow-sm active:scale-95',
            isAiPanelOpen 
              ? 'bg-purple-50 dark:bg-purple-950/30 border-purple-200 dark:border-purple-800 text-purple-700 dark:text-purple-300 hover:bg-purple-100 dark:hover:bg-purple-900/40' 
              : 'bg-white dark:bg-slate-700 border-gray-200 dark:border-slate-600 text-gray-700 dark:text-gray-200 hover:bg-gray-50 dark:hover:bg-slate-600'
          ]"
          title="切换 AI 空间诊断面板"
        >
          <Sparkles class="w-4 h-4" :class="isAiPanelOpen ? 'text-purple-600 dark:text-purple-400 animate-pulse' : 'text-gray-500 dark:text-gray-400'" />
          <span>{{ isAiPanelOpen ? '隐藏 AI 诊断' : 'AI 空间诊断' }}</span>
        </button>

        <!-- 选择特定文件夹 -->
        <button 
          @click="chooseDirectory"
          class="bg-gradient-to-r from-blue-600 to-indigo-600 hover:from-blue-500 hover:to-indigo-500 text-white px-5 py-2.5 rounded-xl text-sm font-medium shadow-md shadow-blue-500/30 hover:shadow-lg hover:shadow-blue-500/40 transition-all duration-300 transform hover:-translate-y-0.5 active:scale-95 flex items-center space-x-2"
        >
          <FolderSearch class="w-4 h-4" />
          <span>选择文件夹分析</span>
        </button>
      </div>
    </header>

    <!-- 1. 初始状态 (Idle) -->
    <div v-if="status === 'idle'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-32 h-32 rounded-full bg-purple-50/80 dark:bg-purple-900/30 border border-purple-100 dark:border-purple-800 flex items-center justify-center mb-8 shadow-md relative animate-pulse">
        <PieChart class="w-16 h-16 text-purple-600 dark:text-purple-400" />
        <div class="absolute -inset-1 rounded-full border border-purple-500/20 dark:border-purple-500/20 animate-ping"></div>
      </div>
      <h3 class="text-2xl font-bold text-gray-800 dark:text-gray-100 mb-4 tracking-tight transition-colors duration-500">准备好磁盘分析了吗？</h3>
      <p class="text-gray-500 dark:text-gray-400 mb-10 max-w-md text-sm leading-relaxed transition-colors duration-500">
        点击下方按钮，我们将为您深度扫描当前用户目录，<br/>自动汇总空间占用情况并生成可视化饼图。
      </p>
      
      <button 
        @click="quickScanDefault"
        class="bg-gradient-to-r from-purple-600 to-fuchsia-600 hover:from-purple-500 hover:to-fuchsia-500 text-white px-10 py-3.5 rounded-full text-base font-semibold shadow-lg shadow-purple-500/30 hover:shadow-xl hover:shadow-purple-500/40 transition-all duration-300 transform hover:scale-105 active:scale-95 flex items-center space-x-2"
      >
        <span>一键分析</span>
      </button>
    </div>

    <!-- 2. 扫描中 (Scanning) -->
    <div v-else-if="status === 'scanning'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-20 h-20 rounded-full border-4 border-primary/20 dark:border-blue-500/20 border-t-primary dark:border-t-blue-400 flex items-center justify-center mb-6 animate-spin">
        <RefreshCw class="w-6 h-6 text-primary dark:text-blue-400 animate-reverse-spin" />
      </div>
      <h3 class="text-xl font-semibold text-gray-700 dark:text-gray-200 mb-2 transition-colors duration-500">正在深度建构全盘目录树...</h3>
      <p class="text-gray-500 dark:text-gray-400 max-w-sm text-sm transition-colors duration-500">正在检索底层文件元数据并建立全局哈希缓存。<br/>这可能需要几秒钟，以为您带来后续毫秒级的秒开下钻体验。</p>
    </div>

    <!-- 3. 分析结果 (Scanned) -->
    <div v-else class="flex-1 flex min-h-0 overflow-hidden">
      <!-- 左侧内容区：饼图 + 列表 -->
      <div class="flex-1 flex flex-col space-y-6 min-h-0 overflow-hidden">
        
        <!-- ECharts 饼图区域 -->
        <div class="fluent-panel p-4 h-56 flex flex-col flex-shrink-0">
          <h4 class="text-xs font-semibold text-gray-400 uppercase tracking-wider mb-2">
            空间分布占比 (总计: {{ formatBytes(totalSize) }})
          </h4>
          <div ref="chartRef" class="flex-1 min-h-0 w-full"></div>
        </div>

        <!-- 目录列表区域 -->
        <div class="fluent-panel flex-1 flex flex-col min-h-0 overflow-hidden">
          <!-- 当前所在路径栏/面包屑 -->
          <div class="flex items-center justify-between bg-gray-50/70 dark:bg-slate-700/50 border-b border-gray-100 dark:border-slate-600/50 px-5 py-2.5 flex-shrink-0 select-none">
            <div class="flex items-center space-x-2">
              <button 
                @click="goBack" 
                :disabled="pathHistory.length === 0"
                :class="[
                  'p-1.5 rounded-lg transition-all',
                  pathHistory.length > 0 
                    ? 'hover:bg-gray-200/80 dark:hover:bg-slate-600 text-gray-700 dark:text-gray-200 cursor-pointer' 
                    : 'text-gray-300 dark:text-slate-500 cursor-not-allowed'
                ]"
                title="返回上一级"
              >
                <ArrowLeft class="w-4 h-4" />
              </button>
              <span class="text-xs font-bold text-gray-400 dark:text-slate-500 flex-shrink-0 uppercase tracking-wider">当前位置:</span>
              <div class="flex items-center space-x-1 text-xs text-gray-600 dark:text-gray-300 overflow-hidden truncate">
                <template v-for="(seg, idx) in pathSegments" :key="idx">
                  <span v-if="idx > 0" class="text-gray-300 dark:text-slate-600 font-medium select-none">></span>
                  <button 
                    @click="navigateToSegment(idx)"
                    class="hover:text-primary dark:hover:text-blue-400 transition-colors font-semibold truncate hover:underline"
                    :class="idx === pathSegments.length - 1 ? 'text-gray-800 dark:text-gray-100 font-bold' : 'text-gray-500 dark:text-slate-400'"
                    :title="currentPath"
                  >
                    {{ seg }}
                  </button>
                </template>
              </div>
            </div>

            <!-- DeepSeek AI 分析按钮 -->
            <button 
              @click="batchAnalyze"
              :disabled="isBatchAnalyzing || allItems.length === 0"
              class="ml-4 flex items-center space-x-1.5 px-3 py-1.5 bg-indigo-50 dark:bg-indigo-900/40 hover:bg-indigo-100 dark:hover:bg-indigo-800/60 text-indigo-600 dark:text-indigo-400 rounded-lg text-xs font-semibold transition-colors disabled:opacity-50 disabled:cursor-not-allowed shadow-sm border border-indigo-100 dark:border-indigo-800"
            >
              <RefreshCw v-if="isBatchAnalyzing" class="w-3.5 h-3.5 animate-spin" />
              <Bot v-else class="w-3.5 h-3.5" />
              <span>{{ isBatchAnalyzing ? '正在批量请求云端...' : 'AI批量分析' }}</span>
            </button>
          </div>

          <!-- 表格头部 -->
          <div class="bg-gray-50/50 dark:bg-slate-700/50 border-b border-gray-100 dark:border-slate-600/50 px-5 py-3 flex text-xs font-semibold text-gray-500 dark:text-slate-400 flex-shrink-0 uppercase tracking-wider">
            <div class="flex-1 min-w-0 mr-4">名称</div>
            <div class="w-24 text-right flex-shrink-0">大小</div>
            <div class="w-36 text-center flex-shrink-0">占比 %</div>
            <div class="w-24 text-right flex-shrink-0">属性</div>
            <div class="w-40 text-right flex-shrink-0">快捷操作</div>
          </div>
          
          <!-- 数据行列表 -->
          <div class="flex-1 overflow-y-auto divide-y divide-gray-100/50 dark:divide-slate-700/50">
            <div 
              v-for="item in allItems" 
              :key="item.path" 
              @click="item.is_dir ? drillDown(item) : null"
              @dblclick="item.is_dir ? drillDown(item) : null"
              :class="[
                'px-5 py-3 flex items-center text-sm transition-all duration-150 cursor-pointer select-none',
                selectedItem?.path === item.path 
                  ? 'bg-primary/5 dark:bg-blue-900/20 border-l-2 border-primary dark:border-blue-400' 
                  : 'hover:bg-white/40 dark:hover:bg-slate-700/50 border-l-2 border-transparent'
              ]"
            >
              <!-- 文件名/文件夹名 -->
              <div class="flex-1 flex items-center space-x-2.5 min-w-0 mr-4">
                <component 
                  :is="item.is_dir ? Folder : File" 
                  :class="['w-4 h-4 flex-shrink-0', item.is_dir ? 'text-blue-500 dark:text-blue-400' : 'text-gray-400 dark:text-slate-500']" 
                />
                <span 
                  class="font-medium truncate"
                  :class="item.is_dir ? 'text-blue-600 dark:text-blue-400 hover:underline cursor-pointer' : 'text-gray-700 dark:text-gray-300'"
                  :title="item.name"
                >
                  {{ item.name }}
                </span>
              </div>

              <!-- 大小 -->
              <div class="w-24 text-right font-semibold text-gray-600 dark:text-gray-300 text-xs flex-shrink-0">
                {{ formatBytes(item.size) }}
              </div>

              <!-- 占比 % 与进度条 -->
              <div class="w-36 flex items-center justify-center space-x-2 px-4 flex-shrink-0">
                <div class="w-16 bg-gray-200/60 dark:bg-slate-700/60 rounded-full h-1.5 overflow-hidden">
                  <div 
                    class="bg-primary dark:bg-blue-500 h-full rounded-full" 
                    :style="{ width: `${totalSize > 0 ? Math.min((item.size / totalSize) * 100, 100) : 0}%` }"
                  ></div>
                </div>
                <span class="text-xs text-gray-500 dark:text-slate-400 font-semibold w-10 text-right">
                  {{ totalSize > 0 ? ((item.size / totalSize) * 100).toFixed(1) : '0.0' }}%
                </span>
              </div>

              <!-- 属性 -->
              <div class="w-24 text-right text-xs flex-shrink-0">
                <span 
                  :class="[
                    'px-2 py-0.5 rounded-full text-[10px] font-medium border',
                    item.is_dir 
                      ? 'bg-blue-50 dark:bg-blue-900/30 text-blue-600 dark:text-blue-400 border-blue-100 dark:border-blue-800' 
                      : 'bg-gray-100 dark:bg-slate-700 text-gray-600 dark:text-gray-300 border-gray-200 dark:border-slate-600'
                  ]"
                >
                  {{ item.is_dir ? '文件夹' : '文件' }}
                </span>
              </div>

              <!-- 操作 -->
              <div class="w-40 text-right flex justify-end space-x-2 flex-shrink-0">
                <button 
                  v-if="aiAnalysisCache[item.path]"
                  @click.stop="selectItem(item)"
                  class="p-1.5 bg-indigo-50 dark:bg-indigo-900/40 hover:bg-indigo-100 dark:hover:bg-indigo-800/60 text-indigo-600 dark:text-indigo-400 rounded-lg transition-colors shadow-sm border border-indigo-100 dark:border-indigo-800"
                  title="查看云端 AI 分析结果"
                >
                  <Sparkles class="w-4 h-4" />
                </button>

                <!-- <button 
                  v-if="item.is_dir"
                  @click.stop="drillDown(item)"
                  class="p-1.5 hover:bg-blue-50 text-blue-500 hover:text-blue-700 rounded-lg transition-colors"
                  title="进入文件夹"
                >
                  <FolderOpen class="w-4 h-4" />
                </button> -->
                <button 
                  @click.stop="locateInExplorer(item.path)"
                  class="p-1.5 hover:bg-gray-100 dark:hover:bg-slate-700 text-gray-400 dark:text-slate-500 hover:text-gray-700 dark:hover:text-gray-300 rounded-lg transition-colors"
                  title="在资源管理器中定位"
                >
                  <ExternalLink class="w-4 h-4" />
                </button>
                <button 
                  v-if="!item.is_dir"
                  @click.stop="deleteItem(item)"
                  class="p-1.5 hover:bg-red-50 dark:hover:bg-red-900/30 text-red-400 hover:text-red-600 dark:hover:text-red-500 rounded-lg transition-colors"
                  title="删除"
                >
                  <Trash2 class="w-4 h-4" />
                </button>
              </div>
            </div>
            
            <div v-if="allItems.length === 0" class="py-8 text-center text-sm text-gray-400 dark:text-slate-500">
              该文件夹为空。
            </div>
          </div>
        </div>

      </div>

      <!-- 右侧：AI 智能诊断栏 -->
      <div 
        :class="[
          'fluent-panel flex flex-col flex-shrink-0 min-h-0 overflow-hidden bg-white/40 dark:bg-slate-800/60 transition-all duration-300 ease-in-out',
          isAiPanelOpen ? 'w-72 p-5 ml-6 opacity-100' : 'w-0 p-0 ml-0 border-0 opacity-0 pointer-events-none'
        ]"
      >
        <div class="flex justify-between items-center mb-4 flex-shrink-0">
          <h3 class="text-base font-bold text-gray-800 dark:text-gray-100 flex items-center space-x-2">
            <Sparkles class="w-4.5 h-4.5 text-purple-600 dark:text-purple-400 animate-pulse" />
            <span>AI 空间诊断</span>
          </h3>
          <button 
            @click="isAiPanelOpen = false"
            class="p-1 hover:bg-gray-100 dark:hover:bg-slate-700 text-gray-400 hover:text-gray-600 dark:hover:text-gray-300 rounded-lg transition-colors"
            title="隐藏诊断面板"
          >
            <X class="w-4 h-4" />
          </button>
        </div>

        <div v-if="!selectedItem" class="flex-1 flex flex-col items-center justify-center text-center p-4">
          <FileQuestion class="w-12 h-12 text-gray-300 dark:text-slate-600 mb-4" />
          <p class="text-sm text-gray-500 dark:text-slate-400">点击左侧列表中的子项，AI 将对文件安全度和清理必要性进行诊断分析。</p>
        </div>

        <div v-else-if="aiLoading" class="flex-1 flex flex-col items-center justify-center text-center p-4">
          <RefreshCw class="w-8 h-8 text-purple-500 dark:text-purple-400 animate-spin mb-4" />
          <p class="text-sm text-gray-500 dark:text-slate-400">AI 正在深度审查该目录并评估风险，请稍候...</p>
        </div>

        <!-- AI 诊断结果展示 -->
        <div v-else class="flex-1 overflow-y-auto space-y-4 pr-1 text-sm text-gray-600 dark:text-gray-300">
          <div v-for="(block, idx) in formattedReport" :key="idx" class="leading-relaxed">
            
            <!-- 标题3 -->
            <div v-if="block.type === 'h3'" class="font-bold text-gray-800 dark:text-gray-200 border-b border-purple-100 dark:border-purple-800 pb-1.5 mb-2 text-sm text-purple-700 dark:text-purple-400">
              {{ block.text }}
            </div>
            
            <!-- 标题4 -->
            <div v-else-if="block.type === 'h4'" class="font-semibold text-gray-800 dark:text-gray-200 mt-3 mb-1 text-xs">
              {{ block.text }}
            </div>
            
            <!-- 警报指示物 -->
            <div 
              v-else-if="block.type === 'alert'" 
              :class="[
                'p-2.5 rounded-lg border font-medium flex items-center space-x-2 text-xs my-2',
                block.text.includes('安全') 
                  ? 'bg-green-50 dark:bg-green-900/30 text-green-700 dark:text-green-400 border-green-200/60 dark:border-green-800' 
                  : block.text.includes('危险') 
                    ? 'bg-red-50 dark:bg-red-900/30 text-red-700 dark:text-red-400 border-red-200/60 dark:border-red-800 animate-pulse' 
                    : 'bg-yellow-50 dark:bg-yellow-900/30 text-yellow-700 dark:text-yellow-400 border-yellow-200/60 dark:border-yellow-800'
              ]"
            >
              <span>{{ block.text }}</span>
            </div>
            
            <!-- Key-Value 行 -->
            <div v-else-if="block.type === 'kv'" class="flex flex-col bg-gray-50/50 dark:bg-slate-700/50 p-2 rounded border border-gray-100/60 dark:border-slate-600/50 text-xs mb-1.5">
              <span class="text-gray-400 dark:text-slate-500 font-medium">{{ block.key }}</span>
              <span class="text-gray-700 dark:text-gray-300 font-semibold break-all select-all mt-0.5">{{ block.val }}</span>
            </div>
            
            <!-- 普通段落 -->
            <p v-else class="text-gray-600 dark:text-gray-400 text-xs leading-normal">
              {{ block.text }}
            </p>

          </div>

          <!-- 定位和删除的侧边快捷操作 -->
          <div class="pt-4 border-t border-gray-100/60 dark:border-slate-700/50 flex space-x-2 flex-shrink-0">
            <button 
              @click="locateInExplorer(selectedItem.path)"
              class="flex-1 border border-gray-200 dark:border-slate-600 hover:border-gray-300 dark:hover:border-slate-500 text-gray-700 dark:text-gray-300 px-3 py-2 rounded-xl text-xs font-semibold transition-colors flex items-center justify-center space-x-1 hover:bg-gray-50 dark:hover:bg-slate-700"
            >
              <ExternalLink class="w-3.5 h-3.5" />
              <span>打开位置</span>
            </button>
            <button 
              @click="deleteItem(selectedItem)"
              class="flex-1 bg-red-500 hover:bg-red-600 text-white px-3 py-2 rounded-xl text-xs font-semibold transition-all hover:shadow-md flex items-center justify-center space-x-1"
            >
              <Trash2 class="w-3.5 h-3.5" />
              <span>执行清理</span>
            </button>
          </div>
        </div>
      </div>

    </div>

    <!-- 删除确认弹窗 -->
    <div v-if="showDeleteModal" class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 backdrop-blur-sm transition-opacity">
      <div class="bg-white dark:bg-slate-800 rounded-2xl shadow-2xl w-96 overflow-hidden transform transition-all border border-gray-100 dark:border-slate-700">
        <div class="p-6">
          <div class="flex items-center justify-center w-14 h-14 mx-auto bg-red-50 dark:bg-red-900/30 rounded-full mb-5">
            <AlertTriangle class="w-7 h-7 text-red-500 dark:text-red-400" />
          </div>
          <h3 class="text-lg font-bold text-center text-gray-900 dark:text-gray-100 mb-2">确认永久删除？</h3>
          <p class="text-sm text-center text-gray-500 dark:text-gray-400 mb-6">
            您确定要彻底清理 {{ itemToDelete?.is_dir ? '文件夹' : '文件' }} <br/>
            <span class="font-bold text-gray-800 dark:text-gray-200">{{ itemToDelete?.name }}</span> 吗？<br/><br/>
            <span class="text-red-500 dark:text-red-400 font-medium px-3 py-1 bg-red-50 dark:bg-red-900/30 rounded text-xs">警告：此操作不可恢复，将释放 {{ formatBytes(itemToDelete?.size || 0) }} 空间</span>
          </p>
          <div class="flex space-x-3">
            <button @click="showDeleteModal = false" :disabled="isDeleting" class="flex-1 px-4 py-2.5 bg-gray-100 dark:bg-slate-700 hover:bg-gray-200 dark:hover:bg-slate-600 text-gray-700 dark:text-gray-200 rounded-xl font-semibold transition-colors disabled:opacity-50">
              取消
            </button>
            <button @click="confirmDelete" :disabled="isDeleting" class="flex-1 px-4 py-2.5 bg-red-500 hover:bg-red-600 dark:bg-red-600 dark:hover:bg-red-700 text-white rounded-xl font-semibold transition-all shadow-sm shadow-red-200 dark:shadow-none flex justify-center items-center disabled:opacity-50">
              <Loader2 v-if="isDeleting" class="w-4 h-4 animate-spin mr-1.5" />
              <span>{{ isDeleting ? '清理中...' : '确定删除' }}</span>
            </button>
          </div>
        </div>
      </div>
    </div>

  </div>
</template>


