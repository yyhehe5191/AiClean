<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { Save, ShieldAlert, Key, Settings, Sparkles, RefreshCw, Eye, EyeOff } from 'lucide-vue-next'

interface AppConfig {
  deepseek_api_key: string;
  deepseek_chunk_size: number;
  delete_to_recycle_bin: boolean;
}

const config = ref<AppConfig>({
  deepseek_api_key: '',
  deepseek_chunk_size: 30,
  delete_to_recycle_bin: false
})

const isLoading = ref(true)
const isSaving = ref(false)
const saveStatus = ref<'idle' | 'success' | 'error'>('idle')
const showApiKey = ref(false)

const loadConfig = async () => {
  try {
    const res = await invoke<AppConfig>('get_config')
    config.value = res
  } catch (err) {
    console.error('Failed to load config:', err)
  } finally {
    isLoading.value = false
  }
}

const saveConfig = async () => {
  isSaving.value = true
  saveStatus.value = 'idle'
  try {
    await invoke('save_config', { config: config.value })
    saveStatus.value = 'success'
    setTimeout(() => {
      saveStatus.value = 'idle'
    }, 3000)
  } catch (err) {
    console.error('Failed to save config:', err)
    saveStatus.value = 'error'
    alert('保存设置失败: ' + err)
  } finally {
    isSaving.value = false
  }
}

onMounted(() => {
  loadConfig()
})
</script>

<template>
  <div class="h-full flex flex-col space-y-6">
    <!-- 头部区域 -->
    <div class="flex items-center justify-between flex-shrink-0">
      <div class="flex items-center space-x-3">
        <div class="w-12 h-12 rounded-2xl bg-gradient-to-br from-amber-500 to-orange-600 flex items-center justify-center shadow-lg shadow-amber-500/30">
          <Settings class="text-white w-6 h-6" />
        </div>
        <div>
          <h2 class="text-2xl font-bold text-gray-800 dark:text-gray-100 tracking-tight transition-colors duration-500">系统设置</h2>
          <p class="text-xs text-gray-500 dark:text-slate-400 mt-1 transition-colors duration-500">配置清理安全级别、深度分析及 API 连接选项</p>
        </div>
      </div>
      
      <!-- 保存按钮 -->
      <button 
        @click="saveConfig"
        :disabled="isLoading || isSaving"
        class="bg-gradient-to-r from-amber-500 to-orange-600 hover:from-amber-400 hover:to-orange-500 disabled:from-gray-300 disabled:to-gray-400 disabled:cursor-not-allowed text-white px-6 py-2.5 rounded-xl text-sm font-semibold transition-all duration-300 shadow-md shadow-amber-500/20 hover:shadow-lg flex items-center space-x-2 transform active:scale-95"
      >
        <RefreshCw v-if="isSaving" class="w-4 h-4 animate-spin" />
        <Save v-else class="w-4 h-4" />
        <span>{{ isSaving ? '保存中...' : '保存更改' }}</span>
      </button>
    </div>

    <!-- 主面板 -->
    <div v-if="isLoading" class="flex-1 fluent-panel flex flex-col items-center justify-center">
      <RefreshCw class="w-8 h-8 text-amber-500 animate-spin mb-2" />
      <span class="text-sm text-gray-500 dark:text-slate-400">正在加载配置...</span>
    </div>

    <div v-else class="flex-1 overflow-y-auto space-y-6 pr-2">
      <!-- 1. 清理行为设置 -->
      <div class="fluent-panel p-6 space-y-5 bg-white/60 dark:bg-slate-800/60">
        <h3 class="text-md font-bold text-gray-800 dark:text-gray-200 border-b border-gray-100 dark:border-slate-700/60 pb-3 flex items-center">
          <ShieldAlert class="w-5 h-5 text-amber-500 mr-2" />
          <span>清理安全配置</span>
        </h3>
        
        <div class="space-y-4">
          <div class="flex items-start justify-between space-x-4">
            <div class="flex-1">
              <label class="text-sm font-semibold text-gray-800 dark:text-gray-200 block mb-1">清理方式</label>
              <span class="text-xs text-gray-500 dark:text-slate-400 leading-relaxed block">
                选择删除文件时的行为。如果您正在调试系统以确认删除缓存是否影响软件，建议选用回收站模式。
              </span>
            </div>
          </div>
          
          <div class="grid grid-cols-1 md:grid-cols-2 gap-4 mt-2">
            <!-- 模式A：回收站 -->
            <div 
              @click="config.delete_to_recycle_bin = true"
              class="border rounded-2xl p-4 cursor-pointer transition-all duration-300 flex flex-col justify-between"
              :class="config.delete_to_recycle_bin 
                ? 'border-amber-500/80 bg-amber-500/5 dark:bg-amber-500/10 shadow-md shadow-amber-500/5' 
                : 'border-gray-200/80 dark:border-slate-700/60 hover:bg-gray-50/50 dark:hover:bg-slate-700/30'"
            >
              <div class="flex items-center justify-between mb-2">
                <span class="text-sm font-bold" :class="config.delete_to_recycle_bin ? 'text-amber-600 dark:text-amber-400' : 'text-gray-700 dark:text-gray-300'">
                  ⚡ 移除到回收站 (推荐开发调试)
                </span>
                <input 
                  type="radio" 
                  name="delete_mode" 
                  :checked="config.delete_to_recycle_bin" 
                  class="custom-checkbox w-4.5 h-4.5 pointer-events-none"
                />
              </div>
              <p class="text-[11px] text-gray-500 dark:text-slate-400 leading-relaxed">
                删除的文件会被移入回收站，而非直接彻底擦除。在发现系统异常时，您可以前往系统回收站手动还原文件。
              </p>
            </div>

            <!-- 模式B：直接删除 -->
            <div 
              @click="config.delete_to_recycle_bin = false"
              class="border rounded-2xl p-4 cursor-pointer transition-all duration-300 flex flex-col justify-between"
              :class="!config.delete_to_recycle_bin 
                ? 'border-blue-500/80 bg-blue-500/5 dark:bg-blue-500/10 shadow-md shadow-blue-500/5' 
                : 'border-gray-200/80 dark:border-slate-700/60 hover:bg-gray-50/50 dark:hover:bg-slate-700/30'"
            >
              <div class="flex items-center justify-between mb-2">
                <span class="text-sm font-bold" :class="!config.delete_to_recycle_bin ? 'text-blue-600 dark:text-blue-400' : 'text-gray-700 dark:text-gray-300'">
                  🚀 直接永久删除
                </span>
                <input 
                  type="radio" 
                  name="delete_mode" 
                  :checked="!config.delete_to_recycle_bin" 
                  class="custom-checkbox w-4.5 h-4.5 pointer-events-none"
                />
              </div>
              <p class="text-[11px] text-gray-500 dark:text-slate-400 leading-relaxed">
                直接从文件系统底层注销和彻底删除，释放空间更快，但不进回收站，文件无法直接恢复，清理速度高。
              </p>
            </div>
          </div>
        </div>
      </div>

      <!-- 2. AI 助手配置 -->
      <div class="fluent-panel p-6 space-y-5 bg-white/60 dark:bg-slate-800/60">
        <h3 class="text-md font-bold text-gray-800 dark:text-gray-200 border-b border-gray-100 dark:border-slate-700/60 pb-3 flex items-center">
          <Sparkles class="w-5 h-5 text-indigo-500 mr-2" />
          <span>DeepSeek AI 云端分析配置</span>
        </h3>
        
        <div class="space-y-4">
          <!-- API KEY -->
          <div class="flex flex-col space-y-1.5">
            <div class="flex justify-between items-center">
              <label class="text-sm font-semibold text-gray-700 dark:text-gray-300 flex items-center">
                <Key class="w-4 h-4 text-gray-400 mr-1.5" />
                <span>DeepSeek API Key</span>
              </label>
              <span class="text-[11px] text-gray-400 dark:text-slate-500">用于调用 AI 批量分析文件安全度</span>
            </div>
            
            <div class="relative flex items-center">
              <input 
                :type="showApiKey ? 'text' : 'password'"
                v-model="config.deepseek_api_key"
                placeholder="请输入您的 sk-xxxxx API 秘钥"
                class="w-full bg-white dark:bg-slate-900/50 border border-gray-200 dark:border-slate-700 rounded-xl px-4 py-2.5 text-sm font-mono text-gray-800 dark:text-gray-100 outline-none focus:border-amber-500 dark:focus:border-amber-500 transition-colors shadow-inner pr-12"
              />
              <button 
                @click="showApiKey = !showApiKey"
                class="absolute right-4 text-gray-400 hover:text-gray-600 dark:hover:text-gray-200 focus:outline-none transition-colors"
              >
                <EyeOff v-if="showApiKey" class="w-4 h-4" />
                <Eye v-else class="w-4 h-4" />
              </button>
            </div>
            <!-- 提示信息 -->
            <p v-if="!config.deepseek_api_key" class="text-[11px] text-amber-500 dark:text-amber-400 mt-1 flex items-center transition-all duration-300">
              <span>💡 秘钥为空时将启用极速本地评估（Mock 模式）</span>
            </p>

          </div>

          <!-- Chunk Size -->
          <div class="flex flex-col space-y-1.5">
            <div class="flex justify-between items-center">
              <label class="text-sm font-semibold text-gray-700 dark:text-gray-300 flex items-center font-sans">
                <span>云端批量分析并行大小 (Chunk Size)</span>
              </label>
              <span class="text-[11px] text-gray-400 dark:text-slate-500">每次最多批量分析的文件数量，范围建议 10-100</span>
            </div>
            <input 
              type="number"
              v-model.number="config.deepseek_chunk_size"
              min="10"
              max="100"
              class="w-32 bg-white dark:bg-slate-900/50 border border-gray-200 dark:border-slate-700 rounded-xl px-4 py-2 text-sm text-gray-800 dark:text-gray-100 outline-none focus:border-amber-500 dark:focus:border-amber-500 transition-colors shadow-inner"
            />
          </div>
        </div>
      </div>
      
      <!-- 保存成功状态提示 -->
      <div 
        v-if="saveStatus === 'success'" 
        class="bg-emerald-500/10 border border-emerald-500/20 text-emerald-600 dark:text-emerald-400 rounded-xl p-4 text-sm font-semibold text-center transition-all"
      >
        🎉 设置保存成功！所有配置已持久化到本地 config.json 文件。
      </div>
    </div>
  </div>
</template>
