<script setup lang="ts">
import { ref, onMounted, onUnmounted, nextTick, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import * as echarts from 'echarts'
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
  FolderOpen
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

// 载入特定文件夹内容
const loadDirectory = async (path: string) => {
  status.value = 'scanning'
  selectedItem.value = null
  aiAnalysisText.value = ''
  
  try {
    const result = await invoke<ScanResult>('get_directory_size', { path })
    allItems.value = result.files
    totalSize.value = result.total_size
    status.value = 'scanned'
    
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

// 选择并分析文件夹
const chooseDirectory = async () => {
  try {
    const dir = await invoke<string>('select_directory')
    if (dir) {
      selectedDir.value = dir
      currentPath.value = dir
      pathHistory.value = []
      await loadDirectory(dir)
    }
  } catch (err) {
    if (err !== 'Operation cancelled') {
      alert('选择文件夹失败: ' + err)
    }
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
  
  chartInstance = echarts.init(chartRef.value)
  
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

// 选中项分析
const selectItem = async (item: FileInfo) => {
  selectedItem.value = item
  aiLoading.value = true
  aiAnalysisText.value = ''
  
  try {
    const report = await invoke<string>('analyze_with_ai', {
      name: item.name,
      path: item.path,
      size: item.size,
      isDir: item.is_dir,
      extension: item.extension
    })
    aiAnalysisText.value = report
  } catch (err) {
    console.error(err)
    aiAnalysisText.value = 'AI 诊断失败，请重试。'
  } finally {
    aiLoading.value = false
  }
}

// 删除项
const deleteItem = async (item: FileInfo) => {
  const confirmMsg = item.is_dir 
    ? `您确定要永久删除文件夹 "${item.name}" 及其所有子文件吗？\n警告：此操作不可恢复！`
    : `您确定要永久删除文件 "${item.name}" 吗？\n警告：此操作不可恢复！`
    
  if (confirm(confirmMsg)) {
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
    } catch (err) {
      alert('删除失败: ' + err)
    }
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

onMounted(() => {
  window.addEventListener('resize', handleResize)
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
        <h2 class="text-2xl font-bold text-gray-800">磁盘空间分析</h2>
        <p class="text-gray-500 mt-1">深度扫描文件夹大小占比，图表化直观呈现空间占用情况</p>
      </div>
      <button 
        @click="chooseDirectory"
        class="bg-primary hover:bg-primary-hover text-white px-5 py-2.5 rounded-xl text-sm font-medium transition-all shadow-md flex items-center space-x-2"
      >
        <FolderSearch class="w-4 h-4" />
        <span>选择文件夹分析</span>
      </button>
    </header>

    <!-- 1. 初始状态 (Idle) -->
    <div v-if="status === 'idle'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-28 h-28 rounded-2xl bg-blue-50/50 border border-blue-100 flex items-center justify-center mb-6 shadow-sm">
        <FolderSearch class="w-14 h-14 text-primary" />
      </div>
      <h3 class="text-xl font-semibold text-gray-700 mb-2">尚未选择分析路径</h3>
      <p class="text-gray-500 mb-8 max-w-sm">点击右上角按钮选择您想要扫描的本地驱动器或特定文件夹，我们将为您进行大小汇总及可视化饼图生成。</p>
    </div>

    <!-- 2. 扫描中 (Scanning) -->
    <div v-else-if="status === 'scanning'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-20 h-20 rounded-full border-4 border-primary/20 border-t-primary flex items-center justify-center mb-6 animate-spin">
        <RefreshCw class="w-6 h-6 text-primary" />
      </div>
      <h3 class="text-lg font-semibold text-gray-700 mb-2">正在深度计算目录空间...</h3>
      <p class="text-gray-500 max-w-xs text-sm">正在检索文件和文件夹元数据，计算并汇总大小。这通常需要几秒钟。</p>
    </div>

    <!-- 3. 分析结果 (Scanned) -->
    <div v-else class="flex-1 flex space-x-6 min-h-0 overflow-hidden">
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
          <div class="flex items-center space-x-2 bg-gray-50/70 border-b border-gray-100 px-5 py-2.5 flex-shrink-0 select-none">
            <button 
              @click="goBack" 
              :disabled="pathHistory.length === 0"
              :class="[
                'p-1.5 rounded-lg transition-all',
                pathHistory.length > 0 
                  ? 'hover:bg-gray-200/80 text-gray-700 cursor-pointer' 
                  : 'text-gray-300 cursor-not-allowed'
              ]"
              title="返回上一级"
            >
              <ArrowLeft class="w-4 h-4" />
            </button>
            <span class="text-xs font-bold text-gray-400 flex-shrink-0 uppercase tracking-wider">当前位置:</span>
            <div class="flex items-center space-x-1 text-xs text-gray-600 overflow-hidden truncate">
              <template v-for="(seg, idx) in pathSegments" :key="idx">
                <span v-if="idx > 0" class="text-gray-300 font-medium select-none">></span>
                <button 
                  @click="navigateToSegment(idx)"
                  class="hover:text-primary transition-colors font-semibold truncate hover:underline"
                  :class="idx === pathSegments.length - 1 ? 'text-gray-800 font-bold' : 'text-gray-500'"
                  :title="currentPath"
                >
                  {{ seg }}
                </button>
              </template>
            </div>
          </div>

          <!-- 表格头部 -->
          <div class="bg-gray-50/50 border-b border-gray-100 px-5 py-3 flex text-xs font-semibold text-gray-500 flex-shrink-0 uppercase tracking-wider">
            <div class="flex-1">名称</div>
            <div class="w-24 text-right">大小</div>
            <div class="w-36 text-center">占比 %</div>
            <div class="w-24 text-right">属性</div>
            <div class="w-36 text-right">快捷操作</div>
          </div>
          
          <!-- 数据行列表 -->
          <div class="flex-1 overflow-y-auto divide-y divide-gray-100/50">
            <div 
              v-for="item in allItems" 
              :key="item.path" 
              @click="selectItem(item)"
              @dblclick="handleDblClick(item)"
              :class="[
                'px-5 py-3 flex items-center text-sm transition-all duration-150 cursor-pointer select-none',
                selectedItem?.path === item.path 
                  ? 'bg-primary/5 border-l-2 border-primary' 
                  : 'hover:bg-white/40 border-l-2 border-transparent'
              ]"
            >
              <!-- 文件名/文件夹名 -->
              <div class="flex-1 flex items-center space-x-2.5 min-w-0 mr-4">
                <component 
                  :is="item.is_dir ? Folder : File" 
                  :class="['w-4 h-4 flex-shrink-0', item.is_dir ? 'text-blue-500' : 'text-gray-400']" 
                />
                <span 
                  @click.stop="item.is_dir ? drillDown(item) : selectItem(item)"
                  class="font-medium truncate"
                  :class="item.is_dir ? 'text-blue-600 hover:underline cursor-pointer' : 'text-gray-700'"
                  :title="item.name"
                >
                  {{ item.name }}
                </span>
              </div>

              <!-- 大小 -->
              <div class="w-24 text-right font-semibold text-gray-600 text-xs">
                {{ formatBytes(item.size) }}
              </div>

              <!-- 占比 % 与进度条 -->
              <div class="w-36 flex items-center justify-center space-x-2 px-4 flex-shrink-0">
                <div class="w-16 bg-gray-200/60 rounded-full h-1.5 overflow-hidden">
                  <div 
                    class="bg-primary h-full rounded-full" 
                    :style="{ width: `${totalSize > 0 ? Math.min((item.size / totalSize) * 100, 100) : 0}%` }"
                  ></div>
                </div>
                <span class="text-xs text-gray-500 font-semibold w-10 text-right">
                  {{ totalSize > 0 ? ((item.size / totalSize) * 100).toFixed(1) : '0.0' }}%
                </span>
              </div>

              <!-- 属性 -->
              <div class="w-24 text-right text-xs">
                <span 
                  :class="[
                    'px-2 py-0.5 rounded-full text-[10px] font-medium border',
                    item.is_dir 
                      ? 'bg-blue-50 text-blue-600 border-blue-100' 
                      : 'bg-gray-100 text-gray-600 border-gray-200'
                  ]"
                >
                  {{ item.is_dir ? '文件夹' : '文件' }}
                </span>
              </div>

              <!-- 操作 -->
              <div class="w-36 text-right flex justify-end space-x-2 flex-shrink-0">
                <button 
                  v-if="item.is_dir"
                  @click.stop="drillDown(item)"
                  class="p-1.5 hover:bg-blue-50 text-blue-500 hover:text-blue-700 rounded-lg transition-colors"
                  title="进入文件夹"
                >
                  <FolderOpen class="w-4 h-4" />
                </button>
                <button 
                  @click.stop="locateInExplorer(item.path)"
                  class="p-1.5 hover:bg-gray-100 text-gray-400 hover:text-gray-700 rounded-lg transition-colors"
                  title="在资源管理器中定位"
                >
                  <ExternalLink class="w-4 h-4" />
                </button>
                <button 
                  @click.stop="deleteItem(item)"
                  class="p-1.5 hover:bg-red-50 text-red-400 hover:text-red-600 rounded-lg transition-colors"
                  title="删除"
                >
                  <Trash2 class="w-4 h-4" />
                </button>
              </div>
            </div>
            
            <div v-if="allItems.length === 0" class="py-8 text-center text-sm text-gray-400">
              该文件夹为空。
            </div>
          </div>
        </div>

      </div>

      <!-- 右侧：AI 智能诊断栏 -->
      <div class="w-80 fluent-panel p-5 flex flex-col flex-shrink-0 min-h-0 overflow-hidden bg-white/40">
        <h3 class="text-base font-bold text-gray-800 mb-4 flex items-center space-x-2 flex-shrink-0">
          <Sparkles class="w-4.5 h-4.5 text-purple-600 animate-pulse" />
          <span>AI 空间诊断</span>
        </h3>

        <!-- AI 未加载状态 -->
        <div v-if="!selectedItem" class="flex-1 flex flex-col items-center justify-center text-center p-4">
          <FileQuestion class="w-12 h-12 text-gray-300 mb-4" />
          <p class="text-sm text-gray-500">点击左侧列表中的子项，AI 将对文件安全度和清理必要性进行诊断分析。</p>
        </div>

        <!-- AI 加载中 -->
        <div v-else-if="aiLoading" class="flex-1 flex flex-col items-center justify-center text-center p-4">
          <RefreshCw class="w-8 h-8 text-purple-500 animate-spin mb-4" />
          <p class="text-sm text-gray-500">AI 正在深度审查该目录并评估风险，请稍候...</p>
        </div>

        <!-- AI 诊断结果展示 -->
        <div v-else class="flex-1 overflow-y-auto space-y-4 pr-1 text-sm text-gray-600">
          <div v-for="(block, idx) in formattedReport" :key="idx" class="leading-relaxed">
            
            <!-- 标题3 -->
            <div v-if="block.type === 'h3'" class="font-bold text-gray-800 border-b border-purple-100 pb-1.5 mb-2 text-sm text-purple-700">
              {{ block.text }}
            </div>
            
            <!-- 标题4 -->
            <div v-else-if="block.type === 'h4'" class="font-semibold text-gray-800 mt-3 mb-1 text-xs">
              {{ block.text }}
            </div>
            
            <!-- 警报指示物 -->
            <div 
              v-else-if="block.type === 'alert'" 
              :class="[
                'p-2.5 rounded-lg border font-medium flex items-center space-x-2 text-xs my-2',
                block.text.includes('安全') 
                  ? 'bg-green-50 text-green-700 border-green-200/60' 
                  : block.text.includes('危险') 
                    ? 'bg-red-50 text-red-700 border-red-200/60 animate-pulse' 
                    : 'bg-yellow-50 text-yellow-700 border-yellow-200/60'
              ]"
            >
              <span>{{ block.text }}</span>
            </div>
            
            <!-- Key-Value 行 -->
            <div v-else-if="block.type === 'kv'" class="flex flex-col bg-gray-50/50 p-2 rounded border border-gray-100/60 text-xs mb-1.5">
              <span class="text-gray-400 font-medium">{{ block.key }}</span>
              <span class="text-gray-700 font-semibold break-all select-all mt-0.5">{{ block.val }}</span>
            </div>
            
            <!-- 普通段落 -->
            <p v-else class="text-gray-600 text-xs leading-normal">
              {{ block.text }}
            </p>

          </div>

          <!-- 定位和删除的侧边快捷操作 -->
          <div class="pt-4 border-t border-gray-100/60 flex space-x-2 flex-shrink-0">
            <button 
              @click="locateInExplorer(selectedItem.path)"
              class="flex-1 border border-gray-200 hover:border-gray-300 text-gray-700 px-3 py-2 rounded-xl text-xs font-semibold transition-colors flex items-center justify-center space-x-1 hover:bg-gray-50"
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
  </div>
</template>


