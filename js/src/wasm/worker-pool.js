const { Worker } = require('worker_threads');
const path = require('path');
const os = require('os');

class WasmWorkerPool {
  constructor(poolSize = os.cpus().length) {
    this.poolSize = poolSize;
    this.workers = [];
    this.workerPath = path.join(__dirname, 'worker.js');
    this.taskQueue = [];
    this.activeWorkers = new Set();

    console.log(`🚀 Creating WASM worker pool with ${poolSize} workers`);
    this.initializeWorkers();
  }

  initializeWorkers() {
    for (let i = 0; i < this.poolSize; i++) {
      const worker = new Worker(this.workerPath);
      worker.workerId = i;
      worker.on('message', (result) => this.handleWorkerMessage(worker, result));
      worker.on('error', (error) => console.error(`Worker ${i} error:`, error));
      this.workers.push(worker);
    }
  }

  handleWorkerMessage(worker, result) {
    this.activeWorkers.delete(worker.workerId);

    if (worker.currentResolve) {
      if (result.success) {
        worker.currentResolve(result);
      } else {
        worker.currentReject(new Error(result.error));
      }
      worker.currentResolve = null;
      worker.currentReject = null;
    }

    // Process next task in queue
    this.processQueue();
  }

  processQueue() {
    if (this.taskQueue.length === 0) return;

    const availableWorker = this.workers.find(w => !this.activeWorkers.has(w.workerId));
    if (!availableWorker) return;

    const { task, data, resolve, reject } = this.taskQueue.shift();
    this.executeTask(availableWorker, task, data, resolve, reject);
  }

  executeTask(worker, task, data, resolve, reject) {
    this.activeWorkers.add(worker.workerId);
    worker.currentResolve = resolve;
    worker.currentReject = reject;

    worker.postMessage({
      task,
      data,
      workerId: worker.workerId
    });
  }

  runTask(task, data) {
    return new Promise((resolve, reject) => {
      const availableWorker = this.workers.find(w => !this.activeWorkers.has(w.workerId));

      if (availableWorker) {
        this.executeTask(availableWorker, task, data, resolve, reject);
      } else {
        // Queue the task
        this.taskQueue.push({ task, data, resolve, reject });
      }
    });
  }

  async parallelSumSquares(numbers) {
    const chunkSize = Math.ceil(numbers.length / this.poolSize);
    const chunks = [];

    for (let i = 0; i < numbers.length; i += chunkSize) {
      chunks.push(numbers.slice(i, i + chunkSize));
    }

    console.log(`🔄 Processing ${numbers.length} numbers in ${chunks.length} chunks`);

    const promises = chunks.map(chunk => this.runTask('sum_squares', chunk));
    const results = await Promise.all(promises);

    const totalSum = results.reduce((sum, result) => sum + result.result, 0);
    console.log(`✅ Completed parallel sum of squares using ${results.length} workers`);

    return totalSum;
  }

  async parallelFibonacciSequence(count) {
    const indices = Array.from({ length: count }, (_, i) => i);
    const chunkSize = Math.ceil(indices.length / this.poolSize);
    const chunks = [];

    for (let i = 0; i < indices.length; i += chunkSize) {
      chunks.push(indices.slice(i, i + chunkSize));
    }

    console.log(`🔄 Computing ${count} fibonacci numbers in ${chunks.length} chunks`);

    const promises = chunks.map(chunk => this.runTask('fibonacci', chunk));
    const results = await Promise.all(promises);

    // Combine and sort results
    const allResults = [];
    results.forEach((result, chunkIndex) => {
      const chunkStart = chunkIndex * chunkSize;
      result.result.forEach((value, localIndex) => {
        allResults[chunkStart + localIndex] = value;
      });
    });

    console.log(`✅ Completed parallel fibonacci sequence using ${results.length} workers`);

    return allResults;
  }

  async terminate() {
    console.log('🛑 Terminating worker pool...');
    const promises = this.workers.map(worker => worker.terminate());
    await Promise.all(promises);
    console.log('✅ All workers terminated');
  }
}

module.exports = WasmWorkerPool;