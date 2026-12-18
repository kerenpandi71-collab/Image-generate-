package com.example.avatarstudio

import android.app.Activity
import android.content.ContentValues
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.provider.MediaStore
import android.view.Gravity
import android.view.View
import android.widget.AdapterView
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.GridLayout
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.RadioButton
import android.widget.RadioGroup
import android.widget.ScrollView
import android.widget.Spinner
import android.widget.TextView
import android.widget.Toast
import androidx.core.content.FileProvider
import java.io.File
import kotlin.concurrent.thread
import kotlin.math.abs
import kotlin.math.roundToInt

class MainActivity : Activity() {

    companion object {
        init {
            System.loadLibrary("engine")
        }
        const val MODE_AVATAR = 0
        const val MODE_WALLPAPER = 1
        val HAIR_COLORS = intArrayOf(
            -0xd4d4c6, -0xc0ccae, -0xa2bfc9, -0xff8fab.toInt(), -0x388200, -0xf0c75e.toInt(),
            -0x300ad, -0x4a351b, -0x726adc, -0x5d4037, -0xccb531, -0x271b45, -0x2ad030, -0x4b531f
        )
        val WALLPAPER_NAMES = arrayOf("Acak 🎲", "🌅 Sunset", "🌊 Ombak", "🌸 Mandala", "✨ Bintang", "🌫️ Nebula")
    }

    private external fun renderImage(
        kind: Int, subtype: Int, seed: Long, gender: Int, hairColor: Int,
        width: Int, height: Int
    ): IntArray

    private var mode = MODE_AVATAR
    private var gender = 0
    private var hairColor = -1
    private var wallpaperSub = 0
    private var seed = 4242L
    private var currentBitmap: Bitmap? = null

    private lateinit var imageView: ImageView
    private lateinit var caption: TextView
    private lateinit var seedInput: EditText
    private lateinit var historyRow: GridLayout
    private lateinit var avatarOptions: LinearLayout
    private lateinit var wallpaperOptions: LinearLayout
    private lateinit var progress: ProgressBar
    private lateinit var avatarBtn: Button
    private lateinit var wallpaperBtn: Button
    private val swatchButtons = mutableListOf<Pair<Button, Int>>()

    private fun dp(v: Int): Int = (v * resources.displayMetrics.density).roundToInt()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(buildUi())
        loadHistory()
        generate()
    }

    private fun label(text: String): TextView {
        return TextView(this).apply {
            this.text = text
            setTextColor(0xFF9E97C6.toInt())
            textSize = 13f
            gravity = Gravity.CENTER
            setPadding(0, dp(8), 0, dp(2))
        }
    }

    private fun chip(text: String, onClick: () -> Unit): Button {
        return Button(this).apply {
            this.text = text
            textSize = 14f
            setAllCaps(false)
            setOnClickListener { onClick() }
        }
    }

    private fun radioRow(options: List<String>, checkedIndex: Int, onPick: (Int) -> Unit): RadioGroup {
        return RadioGroup(this).apply {
            orientation = RadioGroup.HORIZONTAL
            gravity = Gravity.CENTER
            options.forEachIndexed { i, name ->
                val rb = RadioButton(this@MainActivity).apply {
                    text = name
                    setTextColor(Color.WHITE)
                    isChecked = i == checkedIndex
                    setOnClickListener { onPick(i) }
                }
                addView(rb)
            }
        }
    }

    private fun buildUi(): View {
        val root = ScrollView(this).apply {
            setBackgroundColor(0xFF17172B.toInt())
            isFillViewport = true
        }
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(16), dp(16), dp(16), dp(24))
        }
        root.addView(box)

        val title = TextView(this).apply {
            text = "🎨 Avatar Studio"
            textSize = 24f
            setTypeface(typeface, Typeface.BOLD)
            setTextColor(Color.WHITE)
            gravity = Gravity.CENTER
        }
        box.addView(title)
        box.addView(TextView(this).apply {
            text = "Engine Rust native · tanpa AI · tanpa internet"
            textSize = 12f
            setTextColor(0xFF9E97C6.toInt())
            gravity = Gravity.CENTER
        })

        val modeRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            setPadding(0, dp(12), 0, 0)
        }
        avatarBtn = chip("👩 Avatar") { setMode(MODE_AVATAR) }
        wallpaperBtn = chip("🖼️ Wallpaper") { setMode(MODE_WALLPAPER) }
        avatarBtn.layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = dp(6) }
        wallpaperBtn.layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f).apply { marginStart = dp(6) }
        modeRow.addView(avatarBtn)
        modeRow.addView(wallpaperBtn)
        box.addView(modeRow)

        avatarOptions = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        avatarOptions.addView(label("Karakter"))
        avatarOptions.addView(radioRow(listOf("Acak", "Cewek", "Cowok"), 0) { gender = it; generate() })
        avatarOptions.addView(label("Warna rambut"))
        avatarOptions.addView(buildSwatches())
        box.addView(avatarOptions)

        wallpaperOptions = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            visibility = View.GONE
        }
        wallpaperOptions.addView(label("Jenis wallpaper"))
        val spinner = Spinner(this)
        spinner.adapter = ArrayAdapter(this, android.R.layout.simple_spinner_dropdown_item, WALLPAPER_NAMES)
        spinner.onItemSelectedListener = object : AdapterView.OnItemSelectedListener {
            override fun onItemSelected(p: AdapterView<*>?, v: View?, pos: Int, id: Long) {
                wallpaperSub = pos
                generate()
            }
            override fun onNothingSelected(p: AdapterView<*>?) {}
        }
        wallpaperOptions.addView(spinner)
        box.addView(wallpaperOptions)

        box.addView(label("Seed (angka yang sama = gambar yang sama)"))
        val seedRow = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER }
        seedInput = EditText(this).apply {
            inputType = android.text.InputType.TYPE_CLASS_NUMBER or android.text.InputType.TYPE_NUMBER_FLAG_SIGNED
            setText(seed.toString())
            setTextColor(Color.WHITE)
            layoutParams = LinearLayout.LayoutParams(dp(150), LinearLayout.LayoutParams.WRAP_CONTENT)
        }
        val dice = chip("🎲") {
            seed = abs(java.util.Random().nextLong()).coerceAtLeast(1)
            seedInput.setText(seed.toString())
            generate()
        }
        seedRow.addView(seedInput)
        seedRow.addView(dice)
        box.addView(seedRow)

        val genBtn = Button(this).apply {
            text = "✨ Generate"
            textSize = 16f
            setTypeface(typeface, Typeface.BOLD)
            setAllCaps(false)
            setOnClickListener { 
                seed = seedInput.text.toString().toLongOrNull() ?: abs(java.util.Random().nextLong())
                generate()
            }
            layoutParams = LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT).apply {
                setMargins(0, dp(12), 0, 0)
            }
        }
        box.addView(genBtn)

        val frame = FrameLayout(this).apply {
            layoutParams = LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT).apply {
                setMargins(0, dp(12), 0, 0)
            }
        }
        imageView = ImageView(this).apply {
            adjustViewBounds = true
            setBackgroundColor(0xFF23233C.toInt())
        }
        progress = ProgressBar(this).apply {
            layoutParams = FrameLayout.LayoutParams(FrameLayout.LayoutParams.WRAP_CONTENT, FrameLayout.LayoutParams.WRAP_CONTENT, Gravity.CENTER)
            visibility = View.GONE
        }
        frame.addView(imageView)
        frame.addView(progress)
        box.addView(frame)

        caption = TextView(this).apply {
            setTextColor(0xFF9E97C6.toInt())
            textSize = 12f
            gravity = Gravity.CENTER
            setPadding(0, dp(6), 0, 0)
        }
        box.addView(caption)

        val actions = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            setPadding(0, dp(8), 0, 0)
        }
        val saveBtn = chip("💾 Simpan") { saveImage() }
        val shareBtn = chip("📤 Bagikan") { shareBitmap(null) }
        saveBtn.layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f).apply { marginEnd = dp(6) }
        shareBtn.layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f).apply { marginStart = dp(6) }
        actions.addView(saveBtn)
        actions.addView(shareBtn)
        box.addView(actions)

        box.addView(label("Riwayat — ketuk untuk bagikan, tahan untuk hapus"))
        historyRow = GridLayout(this).apply {
            orientation = GridLayout.HORIZONTAL
            rowCount = 1
        }
        val historyScroll = HorizontalScrollView(this).apply { addView(historyRow) }
        box.addView(historyScroll)

        return root
    }

    private fun buildSwatches(): View {
        val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER }
        val wrap = HorizontalScrollView(this).apply { addView(row) }
        fun addSwatch(color: Int?, index: Int) {
            val b = Button(this).apply {
                textSize = 13f
                layoutParams = LinearLayout.LayoutParams(dp(40), dp(40)).apply { setMargins(dp(4), 0, dp(4), 0) }
                if (color == null) {
                    text = "🎲"
                    setBackgroundColor(0xFF3A3A5C.toInt())
                } else {
                    text = ""
                    background = GradientDrawable().apply {
                        shape = GradientDrawable.OVAL
                        setColor(color)
                    }
                }
                setOnClickListener {
                    hairColor = index
                    refreshSwatchSelection()
                    generate()
                }
            }
            swatchButtons.add(b to index)
            row.addView(b)
        }
        addSwatch(null, -1)
        HAIR_COLORS.forEachIndexed { i, c -> addSwatch(c, i) }
        refreshSwatchSelection()
        return wrap
    }

    private fun refreshSwatchSelection() {
        swatchButtons.forEach { (b, idx) ->
            b.alpha = if (idx == hairColor) 1f else 0.5f
        }
    }

    private fun setMode(m: Int) {
        mode = m
        avatarOptions.visibility = if (m == MODE_AVATAR) View.VISIBLE else View.GONE
        wallpaperOptions.visibility = if (m == MODE_WALLPAPER) View.VISIBLE else View.GONE
        avatarBtn.alpha = if (m == MODE_AVATAR) 1f else 0.55f
        wallpaperBtn.alpha = if (m == MODE_WALLPAPER) 1f else 0.55f
        generate()
    }

    private fun generate() {
        val w = 900
        val h = if (mode == MODE_AVATAR) 1170 else 1200
        progress.visibility = View.VISIBLE
        caption.text = "Merender…"
        val kind = mode
        val sub = if (mode == MODE_WALLPAPER) wallpaperSub else 0
        val g = gender
        val hc = hairColor
        val s = seed
        thread {
            val pixels = try {
                renderImage(kind, sub, s, g, hc, w, h)
            } catch (t: Throwable) {
                IntArray(0)
            }
            runOnUiThread {
                progress.visibility = View.GONE
                if (pixels.size == w * h) {
                    val bmp = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
                    bmp.setPixels(pixels, 0, w, 0, 0, w, h)
                    currentBitmap = bmp
                    imageView.setImageBitmap(bmp)
                    val modeName = if (kind == MODE_AVATAR) "Avatar" else "Wallpaper · ${WALLPAPER_NAMES.getOrElse(sub) { "Acak" }}"
                    caption.text = "Seed $s · $modeName"
                } else {
                    caption.text = "Render gagal — coba seed lain"
                }
            }
        }
    }

    private fun saveImage() {
        val bmp = currentBitmap ?: run {
            Toast.makeText(this, "Belum ada gambar", Toast.LENGTH_SHORT).show()
            return
        }
        try {
            val name = "avatar-studio-${System.currentTimeMillis()}.png"
            val values = ContentValues().apply {
                put(MediaStore.Images.Media.DISPLAY_NAME, name)
                put(MediaStore.Images.Media.MIME_TYPE, "image/png")
                put(MediaStore.Images.Media.RELATIVE_PATH, "Pictures/AvatarStudio")
            }
            val uri = contentResolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values) ?: return
            contentResolver.openOutputStream(uri)?.use { bmp.compress(Bitmap.CompressFormat.PNG, 100, it) }
            saveHistory(bmp)
            Toast.makeText(this, "Tersimpan di Galeri 📁 Pictures/AvatarStudio", Toast.LENGTH_SHORT).show()
            loadHistory()
        } catch (t: Throwable) {
            Toast.makeText(this, "Gagal simpan: ${t.message}", Toast.LENGTH_SHORT).show()
        }
    }

    private fun shareBitmap(file: File?) {
        val bmp = currentBitmap
        val target: File = file ?: run {
            if (bmp == null) {
                Toast.makeText(this, "Belum ada gambar", Toast.LENGTH_SHORT).show()
                return
            }
            File(cacheDir, "share.png").also { it.outputStream().use { o -> bmp.compress(Bitmap.CompressFormat.PNG, 100, o) } }
        }
        val uri = FileProvider.getUriForFile(this, "$packageName.fileprovider", target)
        val intent = Intent(Intent.ACTION_SEND).apply {
            type = "image/png"
            putExtra(Intent.EXTRA_STREAM, uri)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        startActivity(Intent.createChooser(intent, "Bagikan gambar"))
    }

    private fun historyDir(): File = File(filesDir, "history").apply { mkdirs() }

    private fun saveHistory(bmp: Bitmap) {
        val f = File(historyDir(), "img-${System.currentTimeMillis()}.png")
        f.outputStream().use { bmp.compress(Bitmap.CompressFormat.PNG, 95, it) }
        val files = historyDir().listFiles()?.sortedByDescending { it.lastModified() } ?: return
        files.drop(30).forEach { it.delete() }
    }

    private fun loadHistory() {
        historyRow.removeAllViews()
        val files = historyDir().listFiles { f -> f.extension == "png" }
            ?.sortedByDescending { it.lastModified() } ?: return
        for (f in files.take(24)) {
            val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            BitmapFactory.decodeFile(f.absolutePath, bounds)
            var sample = 1
            while (bounds.outWidth / sample > 320) sample *= 2
            val opts = BitmapFactory.Options().apply { inSampleSize = sample }
            val bmp = BitmapFactory.decodeFile(f.absolutePath, opts) ?: continue
            val iv = ImageView(this).apply {
                setImageBitmap(bmp)
                scaleType = ImageView.ScaleType.CENTER_CROP
                layoutParams = GridLayout.LayoutParams().apply {
                    width = dp(110)
                    height = dp(110)
                    setMargins(dp(4), dp(4), dp(4), dp(4))
                }
                setOnClickListener { shareBitmap(f) }
                setOnLongClickListener {
                    f.delete()
                    loadHistory()
                    Toast.makeText(this@MainActivity, "Dihapus", Toast.LENGTH_SHORT).show()
                    true
                }
            }
            historyRow.addView(iv)
        }
    }
}
