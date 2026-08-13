namespace xvm
{
    partial class FrmDebug
    {
        /// <summary>
        /// Required designer variable.
        /// </summary>
        private System.ComponentModel.IContainer components = null;

        /// <summary>
        /// Clean up any resources being used.
        /// </summary>
        /// <param name="disposing">true if managed resources should be disposed; otherwise, false.</param>
        protected override void Dispose(bool disposing)
        {
            if (disposing && (components != null))
            {
                components.Dispose();
            }
            base.Dispose(disposing);
        }

        #region Windows Form Designer generated code

        /// <summary>
        /// Required method for Designer support - do not modify
        /// the contents of this method with the code editor.
        /// </summary>
        private void InitializeComponent()
        {
            this.tbState = new System.Windows.Forms.TextBox();
            this.SuspendLayout();
            // 
            // tbState
            // 
            this.tbState.Dock = System.Windows.Forms.DockStyle.Fill;
            this.tbState.Location = new System.Drawing.Point(0, 0);
            this.tbState.Multiline = true;
            this.tbState.Name = "tbState";
            this.tbState.ReadOnly = true;
            this.tbState.ScrollBars = System.Windows.Forms.ScrollBars.Both;
            this.tbState.Size = new System.Drawing.Size(306, 598);
            this.tbState.TabIndex = 0;
            this.tbState.WordWrap = false;
            // 
            // FrmDebug
            // 
            this.AutoScaleDimensions = new System.Drawing.SizeF(6F, 12F);
            this.AutoScaleMode = System.Windows.Forms.AutoScaleMode.Font;
            this.ClientSize = new System.Drawing.Size(306, 598);
            this.ControlBox = false;
            this.Controls.Add(this.tbState);
            this.FormBorderStyle = System.Windows.Forms.FormBorderStyle.FixedDialog;
            this.MaximizeBox = false;
            this.MinimizeBox = false;
            this.Name = "FrmDebug";
            this.ShowIcon = false;
            this.ShowInTaskbar = false;
            this.Text = "Debug State";
            this.ResumeLayout(false);
            this.PerformLayout();

        }

        #endregion

        public System.Windows.Forms.TextBox tbState;

    }
}