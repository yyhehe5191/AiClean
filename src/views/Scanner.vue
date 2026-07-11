<script setup lang="ts">
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { 
  Search, 
  Sparkles, 
  FolderOpen, 
  RefreshCw, 
  Trash2, 
  ExternalLink, 
  X, 
  FileText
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

// AI 诊断模态框状态
const showAiModal = ref(false)
const aiLoading = ref(false)
const diagnosticReports = ref<{ name: string; safety: string; content: string }[]>([])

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
  
  try {
    const result = await invoke<ScanResult>('scan_large_files', {
      targetDir: selectedDir.value,
      minSizeMb: Number(minSizeMb.value)
    })
    files.value = result.files
    totalSize.value = result.total_size
    status.value = 'scanned'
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

// 删除单个大文件
const deleteSingleFile = async (file: FileInfo) => {
  if (confirm(`警告：您确定要永久删除大文件 "${file.name}" 吗？此操作不可逆！`)) {
    try {
      await invoke('delete_file', { path: file.path })
      files.value = files.value.filter(f => f.path !== file.path)
      totalSize.value -= file.size
      selectedPaths.value.delete(file.path)
    } catch (err) {
      alert('删除失败: ' + err)
    }
  }
}

// 批量 AI 诊断
const startBatchAiDiagnosis = async () => {
  if (selectedPaths.value.size === 0) return
  
  diagnosticReports.value = []
  showAiModal.value = true
  aiLoading.value = true
  
  const selectedFiles = files.value.filter(f => selectedPaths.value.has(f.path))
  
  try {
    for (const file of selectedFiles) {
      const report = await invoke<string>('analyze_with_ai', {
        name: file.name,
        path: file.path,
        size: file.size,
        isDir: file.is_dir,
        extension: file.extension
      })
      
      // 提取安全度
      let safety = '🟡 谨慎'
      if (report.includes('🟢 安全')) {
        safety = '🟢 安全'
      } else if (report.includes('⚠️ 危险')) {
        safety = '⚠️ 危险'
      }
      
      diagnosticReports.value.push({
        name: file.name,
        safety,
        content: report
      })
    }
  } catch (err) {
    console.error(err)
    alert('AI 诊断失败: ' + err)
  } finally {
    aiLoading.value = false
  }
}

// 单个 AI 诊断
const startSingleAiDiagnosis = async (file: FileInfo) => {
  diagnosticReports.value = []
  showAiModal.value = true
  aiLoading.value = true
  
  try {
    const report = await invoke<string>('analyze_with_ai', {
      name: file.name,
      path: file.path,
      size: file.size,
      isDir: file.is_dir,
      extension: file.extension
    })
    
    let safety = '🟡 谨慎'
    if (report.includes('🟢 安全')) {
      safety = '🟢 安全'
    } else if (report.includes('⚠️ 危险')) {
      safety = '⚠️ 危险'
    }
    
    diagnosticReports.value.push({
      name: file.name,
      safety,
      content: report
    })
  } catch (err) {
    console.error(err)
    alert('AI 诊断失败: ' + err)
  } finally {
    aiLoading.value = false
  }
}
</script>

<template>
  <div class="h-full flex flex-col space-y-6 overflow-hidden relative">
    <header class="flex justify-between items-center flex-shrink-0">
      <div>
        <h2 class="text-2xl font-bold text-gray-800">大文件扫描</h2>
        <p class="text-gray-500 mt-1">全盘或目录搜索超过指定大小的文件，支持批量 AI 风险诊断</p>
      </div>
    </header>
    
    <!-- 配置与操作面板 -->
    <div class="fluent-panel p-4 flex items-center space-x-4 flex-shrink-0 bg-white/40">
      <!-- 文件夹选择 -->
      <button 
        @click="chooseDirectory"
        class="bg-white hover:bg-gray-50 text-gray-700 px-4 py-2 border border-gray-200 rounded-xl text-sm font-semibold transition-all flex items-center space-x-2 shadow-sm"
      >
        <FolderOpen class="w-4 h-4 text-gray-500" />
        <span class="truncate max-w-[200px]">{{ selectedDir ? selectedDir : '选择扫描路径' }}</span>
      </button>

      <!-- 阈值 -->
      <div class="flex items-center space-x-2">
        <label class="text-xs text-gray-500 font-bold uppercase tracking-wider">大小阈值:</label>
        <select 
          v-model="minSizeMb"
          class="bg-white border border-gray-200 text-gray-700 text-sm rounded-xl focus:ring-primary focus:border-primary block w-32 p-2 outline-none shadow-sm cursor-pointer"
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
          'px-5 py-2.5 rounded-xl text-sm font-medium transition-all shadow-md flex items-center space-x-2',
          selectedDir 
            ? 'bg-primary hover:bg-primary-hover text-white hover:shadow-lg' 
            : 'bg-gray-200 text-gray-400 cursor-not-allowed shadow-none'
        ]"
      >
        <Search class="w-4 h-4" />
        <span>开始扫描</span>
      </button>
      
      <div class="flex-1"></div>
      
      <!-- 批量 AI 诊断 -->
      <button 
        @click="startBatchAiDiagnosis"
        :disabled="selectedPaths.size === 0"
        :class="[
          'px-4 py-2.5 rounded-xl text-sm font-medium transition-all flex items-center space-x-2 shadow-md',
          selectedPaths.size > 0 
            ? 'bg-gradient-to-r from-purple-500 to-indigo-500 hover:from-purple-600 hover:to-indigo-600 text-white hover:shadow-lg' 
            : 'bg-gray-100 text-gray-400 cursor-not-allowed shadow-none'
        ]"
      >
        <Sparkles class="w-4 h-4" />
        <span>批量 AI 诊断 ({{ selectedPaths.size }})</span>
      </button>
    </div>
    
    <!-- 1. 初始状态 (Idle) -->
    <div v-if="status === 'idle'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-28 h-28 rounded-2xl bg-blue-50/50 border border-blue-100 flex items-center justify-center mb-6 shadow-sm">
        <FileText class="w-14 h-14 text-primary" />
      </div>
      <h3 class="text-xl font-semibold text-gray-700 mb-2">准备检索大文件</h3>
      <p class="text-gray-500 mb-8 max-w-sm">请在上方选择您想要扫描的路径和大小阈值，快速锁定隐藏在系统深处的大文件及系统垃圾。</p>
    </div>

    <!-- 2. 扫描中 (Scanning) -->
    <div v-else-if="status === 'scanning'" class="flex-1 fluent-panel p-8 flex flex-col items-center justify-center text-center">
      <div class="w-20 h-20 rounded-full border-4 border-primary/20 border-t-primary flex items-center justify-center mb-6 animate-spin">
        <RefreshCw class="w-6 h-6 text-primary" />
      </div>
      <h3 class="text-lg font-semibold text-gray-700 mb-2">正在深度扫描大文件...</h3>
      <p class="text-gray-500 max-w-xs text-sm">正在检索指定目录下的大文件，这可能需要花费数十秒时间，请稍候。</p>
    </div>
    
    <!-- 3. 扫描完毕大文件列表 (Scanned) -->
    <div v-else class="flex-1 fluent-panel overflow-hidden flex flex-col min-h-0">
      <!-- 表头 -->
      <div class="bg-gray-50/50 border-b border-gray-100 px-6 py-3 flex text-xs font-semibold text-gray-500 flex-shrink-0 uppercase tracking-wider select-none">
        <div class="w-10 flex items-center justify-center">
          <input 
            type="checkbox" 
            :checked="isAllSelected"
            :indeterminate="isIndeterminate"
            @change="toggleSelectAll"
            class="w-4 h-4 text-primary border-gray-300 rounded focus:ring-primary/20 accent-primary"
          />
        </div>
        <div class="flex-1">文件名</div>
        <div class="w-32 text-right">大小</div>
        <div class="w-32 text-right">文件扩展名</div>
        <div class="w-48 text-right">快捷操作</div>
      </div>
      
      <!-- 列表数据 -->
      <div class="flex-1 overflow-y-auto divide-y divide-gray-100/50 min-h-0">
        <div 
          v-for="file in files" 
          :key="file.path" 
          :class="[
            'px-6 py-3 flex items-center text-sm transition-all duration-150',
            selectedPaths.has(file.path) ? 'bg-primary/5' : 'hover:bg-white/40'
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
            <span class="font-semibold text-gray-700 truncate" :title="file.name">{{ file.name }}</span>
            <span class="text-xs text-gray-400 truncate mt-0.5" :title="file.path">{{ file.path }}</span>
          </div>

          <!-- 文件大小 -->
          <div class="w-32 text-right font-bold text-gray-700 text-xs flex-shrink-0">
            {{ formatBytes(file.size) }}
          </div>

          <!-- 扩展名 -->
          <div class="w-32 text-right text-xs text-gray-500 font-medium flex-shrink-0">
            {{ file.extension ? file.extension.toUpperCase() : '无扩展名' }}
          </div>

          <!-- 操作 -->
          <div class="w-48 text-right flex justify-end space-x-2 flex-shrink-0">
            <button 
              @click="startSingleAiDiagnosis(file)"
              class="px-2.5 py-1.5 hover:bg-purple-50 text-purple-600 hover:text-purple-700 rounded-lg text-xs font-semibold flex items-center space-x-1 transition-colors"
              title="AI 诊断"
            >
              <Sparkles class="w-3.5 h-3.5" />
              <span>AI 诊断</span>
            </button>
            <button 
              @click="locateInExplorer(file.path)"
              class="p-1.5 hover:bg-gray-100 text-gray-400 hover:text-gray-700 rounded-lg transition-colors"
              title="在资源管理器中定位"
            >
              <ExternalLink class="w-4 h-4" />
            </button>
            <button 
              @click="deleteSingleFile(file)"
              class="p-1.5 hover:bg-red-50 text-red-400 hover:text-red-600 rounded-lg transition-colors"
              title="删除"
            >
              <Trash2 class="w-4 h-4" />
            </button>
          </div>
        </div>

        <div v-if="files.length === 0" class="py-12 text-center text-sm text-gray-400">
          未检索到符合大小要求的大文件。
        </div>
      </div>
      
      <!-- 底部汇总信息栏 -->
      <div class="bg-gray-50/50 border-t border-gray-100 px-6 py-3.5 flex justify-between items-center text-xs font-medium text-gray-500 flex-shrink-0">
        <div>
          总计找到 <span class="font-bold text-gray-800">{{ files.length }}</span> 个文件，共占空间: 
          <span class="font-extrabold text-primary text-sm ml-1">{{ formatBytes(totalSize) }}</span>
        </div>
        <div class="text-gray-400">
          已选中 {{ selectedPaths.size }} 个项
        </div>
      </div>
    </div>

    <!-- AI 诊断浮层模态框 (Modal) -->
    <div 
      v-if="showAiModal" 
      class="fixed inset-0 z-50 flex items-center justify-center p-6 bg-black/40 backdrop-blur-sm"
    >
      <div class="bg-white rounded-2xl w-full max-w-2xl h-[80vh] flex flex-col shadow-2xl overflow-hidden border border-gray-100">
        <!-- 模态框头部 -->
        <div class="px-6 py-4 border-b border-gray-100 flex justify-between items-center bg-gray-50/80">
          <div class="flex items-center space-x-2">
            <Sparkles class="w-5 h-5 text-purple-600 animate-pulse" />
            <h3 class="font-bold text-gray-800 text-base">AI 智能空间优化诊断</h3>
          </div>
          <button 
            @click="showAiModal = false"
            class="p-1.5 hover:bg-gray-200 text-gray-400 hover:text-gray-600 rounded-full transition-colors"
          >
            <X class="w-4 h-4" />
          </button>
        </div>

        <!-- 模态框内容区 -->
        <div class="flex-1 overflow-y-auto p-6 space-y-6">
          <div v-if="aiLoading" class="h-full flex flex-col items-center justify-center text-center py-12">
            <RefreshCw class="w-10 h-10 text-purple-500 animate-spin mb-4" />
            <p class="text-sm text-gray-500">AI 正在快速分析选中大文件的属性、关联性并进行安全评测，请稍候...</p>
          </div>
          
          <div v-else class="space-y-6">
            <div 
              v-for="(report, idx) in diagnosticReports" 
              :key="idx" 
              class="border border-gray-100 rounded-xl p-4 bg-gray-50/30 shadow-sm relative overflow-hidden"
            >
              <div 
                :class="[
                  'absolute top-0 left-0 right-0 h-1',
                  report.safety.includes('安全') 
                    ? 'bg-green-500' 
                    : report.safety.includes('危险') 
                      ? 'bg-red-500' 
                      : 'bg-yellow-500'
                ]"
              ></div>
              
              <div class="flex items-center justify-between mb-3 text-xs font-semibold">
                <span class="text-gray-700 truncate max-w-[70%] font-bold">{{ report.name }}</span>
                <span 
                  :class="[
                    'px-2 py-0.5 rounded-full border text-[10px]',
                    report.safety.includes('安全') 
                      ? 'bg-green-50 text-green-700 border-green-200/50' 
                      : report.safety.includes('危险') 
                        ? 'bg-red-50 text-red-700 border-red-200/50' 
                        : 'bg-yellow-50 text-yellow-700 border-yellow-200/50'
                  ]"
                >
                  {{ report.safety }}
                </span>
              </div>
              
              <!-- 简单的分析文本展示 -->
              <div class="text-xs text-gray-600 space-y-2 leading-relaxed whitespace-pre-line">
                {{ report.content.substring(report.content.indexOf('#### 建议说明:')) }}
              </div>
            </div>
          </div>
        </div>

        <!-- 模态框底部 -->
        <div class="px-6 py-4 border-t border-gray-100 flex justify-end space-x-3 bg-gray-50/80">
          <button 
            @click="showAiModal = false"
            class="bg-primary hover:bg-primary-hover text-white px-5 py-2 rounded-xl text-xs font-semibold transition-colors shadow-sm"
          >
            我已知晓
          </button>
        </div>
      </div>
    </div>

  </div>
</template>

