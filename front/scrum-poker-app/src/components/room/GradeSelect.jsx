import React from 'react';
import styles from '../../styles/GradeSelect.scss';

const GradeSelect = ({ grades, selectedGrade, onSelect, handleSubmitEstimate, isSubmitting }) => {
  return (
    <div className="grade-select">
      <h3>Select Your Estimate</h3>
      <div className="grade-buttons">
        {grades.map((grade) => (
          <button
            key={grade}
            className={`grade-button ${selectedGrade === grade ? 'selected' : ''}`}
            onClick={() => onSelect(grade)}
          >
            {grade}
          </button>
        ))}
      </div>
      {selectedGrade && (
        <p className={styles.selectedInfo}>
          Selected: <strong>{selectedGrade}</strong>
        </p>
      )}
      <button
        onClick={handleSubmitEstimate}
        disabled={!selectedGrade || isSubmitting}
        className="show-estimates-button"
      >
        {isSubmitting ? 'Submitting...' : 'Submit Estimate'}
      </button>
    </div>
  );
};

export default GradeSelect;