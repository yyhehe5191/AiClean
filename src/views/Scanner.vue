<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { 
  Search, 
  Sparkles, 
  FolderOpen, 
  RefreshCw, 
  Trash2, 
  ExternalLink, 
  X, 
  FileText,
  Bot,
  AlertTriangle,
  Loader2,
  FileSearch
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

// 状态
const selectedDir = ref('')
const minSizeMb = ref(500)
const status = ref<'idle' | 'scanning' | 'scanned'>('idle')
const files = ref<FileInfo[]>([])
const totalSize = ref(0)
const selectedPaths = ref<Set<string>>(new Set())

// AI 云端分析状态
const isBatchAnalyzing = ref(false)
const aiAnalysisCache = ref<Record<string, string>>({})

// AI 报告详情弹窗
const showAiModal = ref(false)
const selectedReport = ref('')
const selectedReportName = ref('')

// 删除确认弹窗
const showDeleteModal = ref(false)
const fileToDelete = ref<FileInfo | null>(null)
const isDeleting = ref(false)

// 字节格式化
const formatBytes = (bytes: number, decimals = 2) => {
  if (bytes === 0) return '0 Bytes'
  const k = 1024
  const dm = decimals < 0 ? 0 : decimals
  const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  return parseFloat((bytes / Math.pow(k, i)).toFixed(dm)) + ' ' + sizes[i]
}

// 选择文件夹
const chooseDirectory = async () => {
  try {
    const dir = await invoke<string>('select_directory')
    if (dir) {
      selectedDir.value = dir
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
    selectedDir.value = defaultDir
    await startScan()
  } catch (err) {
    console.error(err)
  }
}

onMounted(async () => {
  try {
    selectedDir.value = await invoke<string>('get_default_scan_dir')
  } catch (e) {
    console.error('Failed to get default dir:', e)
  }
})

// 开始扫描
const startScan = async () => {
  if (!selectedDir.value) {
    alert('请先选择要扫描的文件夹')
    return
  }
  
  status.value = 'scanning'
  files.value = []
  totalSize.value = 0
  selectedPaths.value.clear()
  aiAnalysisCache.value = {}
  
  try {
    const result = await invoke<ScanResult>('scan_large_files', {
      targetDir: selectedDir.value,
      minSizeMb: Number(minSizeMb.value)
    })
    files.value = result.files
    totalSize.value = result.total_size
    status.value = 'scanned'

    // 加载 SQLite 中的历史 AI 分析缓存
    try {
      const cached = await invoke<Record<string, string>>('get_batch_ai_analysis', {
        paths: result.files.map(f => f.path)
      })
      Object.assign(aiAnalysisCache.value, cached)
    } catch (dbErr) {
      console.error('Failed to load DB cache', dbErr)
    }
  } catch (err) {
    console.error(err)
    status.value = 'idle'
    alert('扫描失败: ' + err)
  }
}

// 列表选择逻辑
const isAllSelected = computed(() => {
  if (files.value.length === 0) return false
  return files.value.every(f => selectedPaths.value.has(f.path))
})

const isIndeterminate = computed(() => {
  if (files.value.length === 0) return false
  return selectedPaths.value.size > 0 && selectedPaths.value.size < files.value.length
})

const toggleSelectAll = () => {
  if (isAllSelected.value) {
    selectedPaths.value.clear()
  } else {
    files.value.forEach(f => selectedPaths.value.add(f.path))
  }
}

const toggleSelect = (path: string) => {
  if (selectedPaths.value.has(path)) {
    selectedPaths.value.delete(path)
  } else {
    selectedPaths.value.add(path)
  }
}

// 在资源管理器中定位
const locateInExplorer = async (path: string) => {
  try {
    await invoke('reveal_in_explorer', { path })
  } catch (err) {
    alert('定位失败: ' + err)
  }
}

// 删除确认
const deleteSingleFile = (file: FileInfo) => {
  fileToDelete.value = file
  showDeleteModal.value = true
}

const confirmDelete = async () => {
  if (!fileToDelete.value) return
  isDeleting.value = true
  const file = fileToDelete.value
  try {
    await invoke('delete_file', { path: file.path })
    await invoke('delete_cache_entry', { path: file.path }).catch(() => {})
    files.value = files.value.filter(f => f.path !== file.path)
    totalSize.value -= file.size
    selectedPaths.value.delete(file.path)
    delete aiAnalysisCache.value[file.path]
    showDeleteModal.value = false
  } catch (err) {
    alert('删除失败: ' + err)
  } finally {
    isDeleting.value = false
    fileToDelete.value = null
  }
}

// ✨ 云端 DeepSeek 批量分析
const batchAnalyze = async () => {
  if (files.value.length === 0) return
  isBatchAnalyzing.value = true
  try {
    const result = await invoke<Record<string, string>>('batch_analyze_with_deepseek', {
      files: files.value
    })
    Object.assign(aiAnalysisCache.value, result)
    await invoke('save_batch_ai_analysis', { results: result }).catch(e => console.error('DB save failed:', e))
  } catch (err) {
    console.error(err)
    alert('AI 批量分析失败: ' + err)
  } finally {
    isBatchAnalyzing.value = false
  }
}

// 查看单个 AI 报告详情
const viewAiReport = (file: FileInfo) => {
  selectedReport.value = aiAnalysisCache.value[file.path] || ''
  selectedReportName.value = file.name
  showAiModal.value = true
}

// 将 Markdown 解析为渲染块
const formattedReport = computed(() => {
  if (!selectedReport.value) return []
  return selectedReport.value.split('\n').map(line => {
    if (line.startsWith('### ')) return { type: 'h3', text: line.replace('### ', '') }
    if (line.startsWith('- **')) {
      const parts = line.replace('- **', '').split('**: ')
      return { type: 'kv', key: parts[0] || '', val: (parts[1] || '').replace(/`/g, '') }
    }
    if (line.startsWith('#### ')) return { type: 'h4', text: line.replace('#### ', '') }
    if (/^[🟢🟡🟠🔴⚠️]/.test(line)) return { type: 'alert', text: line }
    return { type: 'p', text: line.replace(/\*\*/g, '') }
  })
})
</script>

<template>
  <div class="h-full flex flex-col space-y-6 overflow-hidden relative">
    <header class="flex justify-between items-center flex-shrink-0">
      <div>
        <h2 class="text-2xl font-bold text-gray-800 dark:text-gray-100 transition-colors duration-500">大文件扫描</h2>
        <p class="text-gray-500 dark:text-gray-400 mt-1 transition-colors duration-500">全盘或目录搜索超过指定大小的文件，支持 DeepSeek 云端 AI 批量风险诊断</p>
      </div>
    </header>
    
    <!-- 配置与操作面板 -->
    <div class="fluent-panel p-4 flex items-center space-x-4 flex-shrink-0 bg-white/40 dark:bg-slate-800/60">
      <!-- 文件夹选择 -->
      <button 
        @click="chooseDirectory"
        class="bg-white hover:bg-gray-50 dark:bg-slate-700 dark:hover:bg-slate-600 text-gray-700 dark:text-gray-200 px-4 py-2 border border-gray-200 dark:border-slate-600 rounded-xl text-sm font-semibold transition-all flex items-center space-x-2 shadow-sm"
      >
        <FolderOpen class="w-4 h-4 text-gray-500 dark:text-gray-400" />
        <span class="truncate max-w-[200px]">{{ selectedDir ? selectedDir : '选择扫描路径' }}</span>
      </button>

      <!-- 一键扫描默认目录 -->
      <!-- <button 
        @click="quickScanDefault"
        class="bg-blue-50 hover:bg-blue-100 text-blue-600 px-4 py-2 border border-blue-100 rounded-xl text-sm font-semibold transition-all shadow-sm flex items-center space-x-2"
        title="一键扫描当前用户主目录"
      >
        <Sparkles class="w-4 h-4" />
        <span>一键扫描</span>
      </button> -->

      <!-- 阈值 -->
      <div class="flex items-center space-x-2">
        <label class="text-xs text-gray-500 dark:text-gray-400 font-bold uppercase tracking-wider">大小阈值:</label>
        <select 
          v-model="minSizeMb"
          class="bg-white dark:bg-slate-700 border border-gray-200 dark:border-slate-600 text-gray-700 dark:text-gray-200 text-sm rounded-xl focus:ring-primary focus:border-primary block w-32 p-2 outline-none shadow-sm cursor-pointer"
        >
          <option :value="100">大于 100 MB</option>
          <option :value="500">大于 500 MB</option>
          <option :value="1024">大于 1 GB</option>
          <option :value="2048">大于 2 GB</option>
        </select>
      </div>

      <!-- 开始扫描 -->
      <button 
        @click="startScan"
        :disabled="!selectedDir"
        :class="[
          'px-5 py-2.5 rounded-xl text-sm font-semibold transition-all duration-300 flex items-center space-x-2 transform active:scale-95',
          selectedDir 
            ? 'bg-gradient-to-r from-blue-600 to-indigo-600 hover:from-blue-500 hover:to-indigo-500 text-white shadow-md shadow-blue-500/30 hover:shadow-lg hover:shadow-blue-500/40 hover:-translate-y-0.5' 
            : 'bg-gray-200 dark:bg-slate-700 text-gray-400 dark:text-slate-500 cursor-not-allowed shadow-none'
        ]"
      >
        <Search class="w-4 h-4" />
        <span>开始扫描</span>
      </button>
      
      <div class="flex-1"></div>
      
      <!-- ✨ DeepSeek AI 批量分析按鈕 -->
      <button 
        @click="batchAnalyze"
        :disabled="isBatchAnalyzing || files.length === 0"
        class="ml-4 flex items-center space-x-1.5 px-3 py-1.5 bg-indigo-50 dark:bg-indigo-900/40 hover:bg-indigo-100 dark:hover:bg-indigo-800/60 text-indigo-600 dark:text-indigo-400 rounded-lg text-xs font-semibold transition-colors disabled:opacity-50 disabled:cursor-not-allowed shadow-sm border border-indigo-100 dark:border-indigo-800"
      >
        <RefreshCw v-if="isBatchAnalyzing" class="w-3.5 h-3.5 animate-spin" />
        <Bot v-else class="w-3.5 h-3.5" />
        <span>{{ isBatchAnalyzing ? '正在批量请求云端...' : 'AI批量分析' }}</span>
      </button>
    </div>
    
    <!-- 1. 初始状态 (Idle) -->
    <div v-if="status === 'idle'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-32 h-32 rounded-full bg-emerald-50/80 dark:bg-emerald-900/30 border border-emerald-100 dark:border-emerald-800 flex items-center justify-center mb-8 shadow-md relative animate-pulse">
        <FileSearch class="w-16 h-16 text-emerald-600 dark:text-emerald-400" />
        <div class="absolute -inset-1 rounded-full border border-emerald-500/30 dark:border-emerald-500/20 animate-ping"></div>
      </div>
      <h3 class="text-2xl font-bold text-gray-800 dark:text-gray-100 mb-4 tracking-tight transition-colors duration-500">准备好大文件扫描了吗？</h3>
      <p class="text-gray-500 dark:text-gray-400 mb-10 max-w-md text-sm leading-relaxed transition-colors duration-500">
        点击下方按钮，我们将为您深度扫描当前用户目录，<br/>快速锁定隐藏在系统深处的大文件及系统垃圾。
      </p>

      <button 
        @click="quickScanDefault"
        class="bg-gradient-to-r from-emerald-600 to-teal-500 hover:from-emerald-500 hover:to-teal-400 text-white px-10 py-3.5 rounded-full text-base font-semibold shadow-lg shadow-emerald-500/30 hover:shadow-xl hover:shadow-emerald-500/40 transition-all duration-300 transform hover:scale-105 active:scale-95 flex items-center space-x-2"
      >
        <span>一键极速扫描</span>
      </button>
    </div>

    <!-- 2. 扫描中 (Scanning) -->
    <div v-else-if="status === 'scanning'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-20 h-20 rounded-full border-4 border-primary/20 dark:border-blue-500/20 border-t-primary dark:border-t-blue-400 flex items-center justify-center mb-6 animate-spin">
        <RefreshCw class="w-6 h-6 text-primary dark:text-blue-400" />
      </div>
      <h3 class="text-lg font-semibold text-gray-700 dark:text-gray-200 mb-2 transition-colors duration-500">正在深度扫描大文件...</h3>
      <p class="text-gray-500 dark:text-gray-400 max-w-xs text-sm transition-colors duration-500">正在检索指定目录下的大文件，这可能需要花费数十秒时间，请稍候。</p>
    </div>
    
    <!-- 3. 扫描完毕大文件列表 (Scanned) -->
    <div v-else class="flex-1 fluent-panel overflow-hidden flex flex-col min-h-0 bg-white/60 dark:bg-slate-800/80">
      <!-- 表头 -->
      <div class="bg-gray-50/50 dark:bg-slate-700/50 border-b border-gray-100 dark:border-slate-600/50 px-6 py-3 flex text-xs font-semibold text-gray-500 dark:text-slate-400 flex-shrink-0 uppercase tracking-wider select-none">
        <div class="w-10 flex items-center justify-center">
          <input 
            type="checkbox" 
            :checked="isAllSelected"
            :indeterminate="isIndeterminate"
            @change="toggleSelectAll"
            class="w-4 h-4 text-primary border-gray-300 rounded focus:ring-primary/20 accent-primary"
          />
        </div>
        <div class="flex-1 min-w-0 mr-4">文件名</div>
        <div class="w-32 text-right flex-shrink-0">大小</div>
        <div class="w-32 text-right flex-shrink-0">文件扩展名</div>
        <div class="w-48 text-right flex-shrink-0">快捷操作</div>
      </div>
      
      <!-- 列表数据 -->
      <div class="flex-1 overflow-y-auto divide-y divide-gray-100/50 dark:divide-slate-700/50 min-h-0">
        <div 
          v-for="file in files" 
          :key="file.path" 
          :class="[
            'px-6 py-3 flex items-center text-sm transition-all duration-150',
            selectedPaths.has(file.path) ? 'bg-primary/5 dark:bg-blue-900/20' : 'hover:bg-white/40 dark:hover:bg-slate-700/50'
          ]"
        >
          <!-- 复选框 -->
          <div class="w-10 flex items-center justify-center flex-shrink-0">
            <input 
              type="checkbox" 
              :checked="selectedPaths.has(file.path)"
              @change="toggleSelect(file.path)"
              class="w-4 h-4 text-primary border-gray-300 rounded focus:ring-primary/20 accent-primary"
            />
          </div>

          <!-- 文件名与路径 -->
          <div class="flex-1 min-w-0 mr-4 flex flex-col">
            <span class="font-semibold text-gray-700 dark:text-gray-200 truncate" :title="file.name">{{ file.name }}</span>
            <span class="text-xs text-gray-400 dark:text-slate-500 truncate mt-0.5" :title="file.path">{{ file.path }}</span>
          </div>

          <!-- 文件大小 -->
          <div class="w-32 text-right font-bold text-gray-700 dark:text-gray-300 text-xs flex-shrink-0">
            {{ formatBytes(file.size) }}
          </div>

          <!-- 扩展名 -->
          <div class="w-32 text-right text-xs text-gray-500 dark:text-slate-400 font-medium flex-shrink-0">
            {{ file.extension ? file.extension.toUpperCase() : '无扩展名' }}
          </div>

          <!-- 操作 -->
          <div class="w-48 text-right flex justify-end space-x-2 flex-shrink-0">
            <!-- AI 徽章：仅分析完成后显示 -->
            <button 
              v-if="aiAnalysisCache[file.path]"
              @click="viewAiReport(file)"
              class="p-1.5 bg-indigo-50 dark:bg-indigo-900/40 hover:bg-indigo-100 dark:hover:bg-indigo-800/60 text-indigo-600 dark:text-indigo-400 rounded-lg transition-colors shadow-sm border border-indigo-100 dark:border-indigo-800"
              title="查看云端 AI 分析结果"
            >
              <Sparkles class="w-4 h-4" />
            </button>
            <button 
              @click="locateInExplorer(file.path)"
              class="p-1.5 hover:bg-gray-100 dark:hover:bg-slate-700 text-gray-400 dark:text-slate-500 hover:text-gray-700 dark:hover:text-gray-300 rounded-lg transition-colors"
              title="在资源管理器中定位"
            >
              <ExternalLink class="w-4 h-4" />
            </button>
            <button 
              @click="deleteSingleFile(file)"
              class="p-1.5 hover:bg-red-50 dark:hover:bg-red-900/30 text-red-400 hover:text-red-600 dark:hover:text-red-500 rounded-lg transition-colors"
              title="删除"
            >
              <Trash2 class="w-4 h-4" />
            </button>
          </div>
        </div>

        <div v-if="files.length === 0" class="py-12 text-center text-sm text-gray-400 dark:text-slate-500">
          未检索到符合大小要求的大文件。
        </div>
      </div>
      
      <!-- 底部汇总信息栏 -->
      <div class="bg-gray-50/50 dark:bg-slate-700/50 border-t border-gray-100 dark:border-slate-600/50 px-6 py-3.5 flex justify-between items-center text-xs font-medium text-gray-500 dark:text-slate-400 flex-shrink-0">
        <div>
          总计找到 <span class="font-bold text-gray-800 dark:text-gray-200">{{ files.length }}</span> 个文件，共占空间: 
          <span class="font-extrabold text-primary dark:text-blue-400 text-sm ml-1">{{ formatBytes(totalSize) }}</span>
        </div>
        <div class="text-gray-400 dark:text-slate-500">
          已选中 {{ selectedPaths.size }} 个项
        </div>
      </div>
    </div>

    <!-- AI 报告详情弹窗 -->
    <div 
      v-if="showAiModal" 
      class="fixed inset-0 z-50 flex items-center justify-center p-6 bg-black/40 backdrop-blur-sm"
    >
      <div class="bg-white dark:bg-slate-800 rounded-2xl w-full max-w-2xl h-[80vh] flex flex-col shadow-2xl overflow-hidden border border-gray-100 dark:border-slate-700">
        <!-- 模态框头部 -->
        <div class="px-6 py-4 border-b border-gray-100 dark:border-slate-700 flex justify-between items-center bg-gray-50/80 dark:bg-slate-700/50">
          <div class="flex items-center space-x-2 min-w-0">
            <Sparkles class="w-5 h-5 text-indigo-500 dark:text-indigo-400 animate-pulse flex-shrink-0" />
            <h3 class="font-bold text-gray-800 dark:text-gray-100 text-base truncate" :title="selectedReportName">{{ selectedReportName }}</h3>
          </div>
          <button 
            @click="showAiModal = false"
            class="p-1.5 hover:bg-gray-200 dark:hover:bg-slate-600 text-gray-400 dark:text-slate-500 hover:text-gray-600 dark:hover:text-gray-300 rounded-full transition-colors flex-shrink-0 ml-4"
          >
            <X class="w-4 h-4" />
          </button>
        </div>

        <!-- 报告内容 -->
        <div class="flex-1 overflow-y-auto p-6 space-y-1.5">
          <template v-for="(block, idx) in formattedReport" :key="idx">
            <div 
              v-if="block.type === 'h3'"
              :class="[
                'p-2.5 rounded-lg border font-semibold flex items-center space-x-2 text-sm my-2',
                block.text.includes('安全') 
                  ? 'bg-green-50 dark:bg-green-900/30 text-green-700 dark:text-green-400 border-green-200/60 dark:border-green-800' 
                  : block.text.includes('危险') || block.text.includes('极度')
                    ? 'bg-red-50 dark:bg-red-900/30 text-red-700 dark:text-red-400 border-red-200/60 dark:border-red-800' 
                    : block.text.includes('高风险') || block.text.includes('🟠')
                      ? 'bg-orange-50 dark:bg-orange-900/30 text-orange-700 dark:text-orange-400 border-orange-200/60 dark:border-orange-800'
                      : 'bg-yellow-50 dark:bg-yellow-900/30 text-yellow-700 dark:text-yellow-400 border-yellow-200/60 dark:border-yellow-800'
              ]"
            >
              <span>{{ block.text }}</span>
            </div>
            <div v-else-if="block.type === 'h4'" class="font-semibold text-gray-800 dark:text-gray-200 mt-3 mb-1 text-xs">
              {{ block.text }}
            </div>
            <div v-else-if="block.type === 'kv'" class="flex flex-col bg-gray-50/50 dark:bg-slate-700/50 p-2 rounded border border-gray-100/60 dark:border-slate-600/50 text-xs mb-1.5">
              <span class="text-gray-400 dark:text-slate-500 font-medium">{{ block.key }}</span>
              <span class="text-gray-700 dark:text-gray-300 font-semibold break-all select-all mt-0.5">{{ block.val }}</span>
            </div>
            <p v-else-if="block.text" class="text-gray-600 dark:text-gray-400 text-xs leading-normal">{{ block.text }}</p>
          </template>
        </div>

        <!-- 模态框底部 -->
        <div class="px-6 py-4 border-t border-gray-100 dark:border-slate-700 flex justify-end bg-gray-50/80 dark:bg-slate-700/50">
          <button 
            @click="showAiModal = false"
            class="bg-gradient-to-r from-blue-600 to-indigo-600 hover:from-blue-500 hover:to-indigo-500 text-white px-5 py-2 rounded-xl text-xs font-semibold transition-colors shadow-md shadow-blue-500/30"
          >
            我已知晓
          </button>
        </div>
      </div>
    </div>

    <!-- 删除确认弹窗 -->
    <div v-if="showDeleteModal" class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 backdrop-blur-sm">
      <div class="bg-white rounded-2xl shadow-2xl w-96 overflow-hidden border border-gray-100">
        <div class="p-6">
          <div class="flex items-center justify-center w-14 h-14 mx-auto bg-red-50 rounded-full mb-5">
            <AlertTriangle class="w-7 h-7 text-red-500" />
          </div>
          <h3 class="text-lg font-bold text-center text-gray-900 mb-2">确认永久删除？</h3>
          <p class="text-sm text-center text-gray-500 mb-6">
            您确定要彻底清理大文件 <br/>
            <span class="font-bold text-gray-800">{{ fileToDelete?.name }}</span> 吗？<br/><br/>
            <span class="text-red-500 font-medium px-3 py-1 bg-red-50 rounded text-xs">警告：此操作不可恢复，将释放 {{ formatBytes(fileToDelete?.size || 0) }} 空间</span>
          </p>
          <div class="flex space-x-3">
            <button @click="showDeleteModal = false" :disabled="isDeleting" class="flex-1 px-4 py-2.5 bg-gray-100 hover:bg-gray-200 text-gray-700 rounded-xl font-semibold transition-colors disabled:opacity-50">
              取消
            </button>
            <button @click="confirmDelete" :disabled="isDeleting" class="flex-1 px-4 py-2.5 bg-red-500 hover:bg-red-600 text-white rounded-xl font-semibold transition-all shadow-sm shadow-red-200 flex justify-center items-center disabled:opacity-50">
              <Loader2 v-if="isDeleting" class="w-4 h-4 animate-spin mr-1.5" />
              <span>{{ isDeleting ? '清理中...' : '确定删除' }}</span>
            </button>
          </div>
        </div>
      </div>
    </div>

  </div>
</template>

