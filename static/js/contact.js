// Contact form management JavaScript
class ContactManager {
    constructor() {
        this.form = document.getElementById('contact-form');
        this.init();
    }

    init() {
        this.setupFormValidation();
        this.setupFormSubmission();
        this.loadSavedData();
    }

    setupFormValidation() {
        const inputs = this.form.querySelectorAll('input, textarea');
        
        inputs.forEach(input => {
            input.addEventListener('blur', () => this.validateField(input));
            input.addEventListener('input', () => this.clearFieldError(input));
        });
    }

    setupFormSubmission() {
        this.form.addEventListener('submit', (e) => {
            e.preventDefault();
            this.handleFormSubmission();
        });

        // Auto-save form data as user types
        const inputs = this.form.querySelectorAll('input, textarea');
        inputs.forEach(input => {
            input.addEventListener('input', () => this.saveFormData());
        });
    }

    validateField(field) {
        const value = field.value.trim();
        const fieldName = field.name;
        let isValid = true;
        let errorMessage = '';

        // Remove existing error styling
        this.clearFieldError(field);

        // Validation rules
        switch (fieldName) {
            case 'name':
                if (!value) {
                    errorMessage = 'Name is required';
                    isValid = false;
                } else if (value.length < 2) {
                    errorMessage = 'Name must be at least 2 characters';
                    isValid = false;
                }
                break;

            case 'email':
                const emailRegex = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
                if (!value) {
                    errorMessage = 'Email is required';
                    isValid = false;
                } else if (!emailRegex.test(value)) {
                    errorMessage = 'Please enter a valid email address';
                    isValid = false;
                }
                break;

            case 'phone':
                if (value && !/^\+?[\d\s\-\(\)]+$/.test(value)) {
                    errorMessage = 'Please enter a valid phone number';
                    isValid = false;
                }
                break;

            case 'message':
                if (!value) {
                    errorMessage = 'Message is required';
                    isValid = false;
                } else if (value.length < 10) {
                    errorMessage = 'Message must be at least 10 characters';
                    isValid = false;
                }
                break;
        }

        if (!isValid) {
            this.showFieldError(field, errorMessage);
        }

        return isValid;
    }

    showFieldError(field, message) {
        field.classList.add('border-red-500', 'ring-red-500');
        field.classList.remove('border-gray-300');
        
        // Remove existing error message
        const existingError = field.parentNode.querySelector('.error-message');
        if (existingError) {
            existingError.remove();
        }

        // Add new error message
        const errorDiv = document.createElement('div');
        errorDiv.className = 'error-message text-red-500 text-sm mt-1';
        errorDiv.textContent = message;
        field.parentNode.appendChild(errorDiv);
    }

    clearFieldError(field) {
        field.classList.remove('border-red-500', 'ring-red-500');
        field.classList.add('border-gray-300');
        
        const errorMessage = field.parentNode.querySelector('.error-message');
        if (errorMessage) {
            errorMessage.remove();
        }
    }

    validateForm() {
        const inputs = this.form.querySelectorAll('input[required], textarea[required]');
        let isValid = true;

        inputs.forEach(input => {
            if (!this.validateField(input)) {
                isValid = false;
            }
        });

        return isValid;
    }

    handleFormSubmission() {
        if (!this.validateForm()) {
            window.app.showNotification('Please fix the errors in the form', 'error');
            return;
        }

        // Get form data
        const formData = this.getFormData();
        
        // Show loading state
        const submitButton = this.form.querySelector('button[type="submit"]');
        const originalButtonText = submitButton.innerHTML;
        submitButton.innerHTML = '<i class="fas fa-spinner fa-spin mr-2"></i>Sending...';
        submitButton.disabled = true;

        // Simulate form submission (in real app, this would be an API call)
        setTimeout(() => {
            this.submitForm(formData)
                .then(() => {
                    window.app.showNotification('Thank you! Your message has been sent successfully.', 'success');
                    this.resetForm();
                })
                .catch(() => {
                    window.app.showNotification('Sorry, there was an error sending your message. Please try again.', 'error');
                })
                .finally(() => {
                    submitButton.innerHTML = originalButtonText;
                    submitButton.disabled = false;
                });
        }, 1000);
    }

    getFormData() {
        const formData = new FormData(this.form);
        const data = {};
        
        for (let [key, value] of formData.entries()) {
            data[key] = value;
        }
        
        // Add timestamp
        data.timestamp = new Date().toISOString();
        
        return data;
    }

    async submitForm(data) {
        // In a real application, this would send data to a server
        // For now, we'll just save to localStorage as a demo
        
        const submissions = window.app.getFromLocalStorage('contactSubmissions') || [];
        submissions.push(data);
        window.app.saveToLocalStorage('contactSubmissions', submissions);
        
        // Simulate network delay
        return new Promise((resolve) => {
            setTimeout(resolve, 1000);
        });
    }

    resetForm() {
        this.form.reset();
        this.clearSavedData();
        
        // Clear any validation errors
        const inputs = this.form.querySelectorAll('input, textarea');
        inputs.forEach(input => this.clearFieldError(input));
    }

    saveFormData() {
        const formData = this.getFormData();
        window.app.saveToLocalStorage('contactFormDraft', formData);
    }

    loadSavedData() {
        const savedData = window.app.getFromLocalStorage('contactFormDraft');
        if (savedData) {
            // Restore form data
            Object.keys(savedData).forEach(key => {
                const field = this.form.querySelector(`[name="${key}"]`);
                if (field && savedData[key]) {
                    field.value = savedData[key];
                }
            });
        }
    }

    clearSavedData() {
        window.app.saveToLocalStorage('contactFormDraft', null);
    }

    // Method to get all contact submissions (for admin purposes)
    getSubmissions() {
        return window.app.getFromLocalStorage('contactSubmissions') || [];
    }

    // Method to export submissions as CSV
    exportSubmissions() {
        const submissions = this.getSubmissions();
        if (submissions.length === 0) {
            window.app.showNotification('No submissions to export', 'info');
            return;
        }

        const csvContent = this.convertToCSV(submissions);
        this.downloadCSV(csvContent, 'contact-submissions.csv');
    }

    convertToCSV(data) {
        const headers = ['Name', 'Email', 'Phone', 'Message', 'Timestamp'];
        const csvArray = [headers.join(',')];

        data.forEach(item => {
            const row = [
                this.escapeCSV(item.name || ''),
                this.escapeCSV(item.email || ''),
                this.escapeCSV(item.phone || ''),
                this.escapeCSV(item.message || ''),
                this.escapeCSV(item.timestamp || '')
            ];
            csvArray.push(row.join(','));
        });

        return csvArray.join('\n');
    }

    escapeCSV(str) {
        if (str.includes(',') || str.includes('"') || str.includes('\n')) {
            return `"${str.replace(/"/g, '""')}"`;
        }
        return str;
    }

    downloadCSV(csvContent, filename) {
        const blob = new Blob([csvContent], { type: 'text/csv;charset=utf-8;' });
        const link = document.createElement('a');
        
        if (link.download !== undefined) {
            const url = URL.createObjectURL(blob);
            link.setAttribute('href', url);
            link.setAttribute('download', filename);
            link.style.visibility = 'hidden';
            document.body.appendChild(link);
            link.click();
            document.body.removeChild(link);
        }
    }
}

// Initialize contact manager when DOM is loaded
document.addEventListener('DOMContentLoaded', () => {
    window.contactManager = new ContactManager();
});
